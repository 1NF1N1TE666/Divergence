// param hooks: finds the game's get_param functions in memory and replaces their results
// with Divergence's param values
use super::*;
use skyline::hooks::{getRegionAddress, Region};

static mut INT_OFFSET: usize = 0x4e53a0;
static mut FLOAT_OFFSET: usize = 0x4e53e0;

// the params these hooks change, hashed once here since the hooks run for every param the game reads
const COMMON: u64 = hash40("common");
const WALL_JUMP_TYPE: u64 = hash40("wall_jump_type");
const PASSIVE_WALL_JUMP_X_SPEED: u64 = hash40("passive_wall_jump_x_speed");
const PASSIVE_WALL_JUMP_Y_SPEED: u64 = hash40("passive_wall_jump_y_speed");
const PARAM_SPECIAL_HI: u64 = hash40("param_special_hi");
const WALL_HIT_MAX: u64 = hash40("wall_hit_max");
const AIR_LASSO_LANDING_FRAME: u64 = hash40("air_lasso_landing_frame");
const LANDING_ATTACK_AIR_FRAME_N: u64 = hash40("landing_attack_air_frame_n");
const LANDING_ATTACK_AIR_FRAME_F: u64 = hash40("landing_attack_air_frame_f");
const LANDING_ATTACK_AIR_FRAME_B: u64 = hash40("landing_attack_air_frame_b");
const LANDING_ATTACK_AIR_FRAME_HI: u64 = hash40("landing_attack_air_frame_hi");
const LANDING_ATTACK_AIR_FRAME_LW: u64 = hash40("landing_attack_air_frame_lw");
const LANDING_FRAME: u64 = hash40("landing_frame");
const LANDING_FRAME_LIGHT: u64 = hash40("landing_frame_light");
const TREAD_RANGE_W: u64 = hash40("tread_range_w");
const TREAD_RANGE_H: u64 = hash40("tread_range_h");
const TREAD_FALL_RECOVERY_FRAME: u64 = hash40("tread_fall_recovery_frame");
const TREAD_JUMP_SPEED_Y: u64 = hash40("tread_jump_speed_y");
const TREAD_JUMP_SPEED_Y_MUL: u64 = hash40("tread_jump_speed_y_mul");
const TREAD_MINI_JUMP_SPEED_Y: u64 = hash40("tread_mini_jump_speed_y");
const TREAD_MINI_JUMP_SPEED_Y_MUL: u64 = hash40("tread_mini_jump_speed_y_mul");
const JUMP_SPEED_Y: u64 = hash40("jump_speed_y");
const MINI_JUMP_SPEED_Y: u64 = hash40("mini_jump_speed_y");
const JUMP_AERIAL_SPEED_Y: u64 = hash40("jump_aerial_speed_y");
const DIVE_SPEED_Y: u64 = hash40("dive_speed_y");
const AIR_SPEED_Y_STABLE: u64 = hash40("air_speed_y_stable");
const GROUND_BRAKE: u64 = hash40("ground_brake");
const DASH_SPEED: u64 = hash40("dash_speed");
const RUN_SPEED_MAX: u64 = hash40("run_speed_max");
const HIT_STOP_DELAY_FLICK_MUL: u64 = hash40("hit_stop_delay_flick_mul");
const HIT_STOP_DELAY_AUTO_MUL: u64 = hash40("hit_stop_delay_auto_mul");
const DAMAGE_FLY_CORRECTION_MAX: u64 = hash40("damage_fly_correction_max");

// claude code: universal movement rules for fighters' own attributes. `get` reads another attribute the way the hook
// sees it (slotted values included)
unsafe fn universal_param(param_type: u64, ret: f32, get: impl Fn(u64) -> f32) -> f32 {
    match param_type {
        // fast fall is always fall speed x1.75, whatever the fighter's own is
        DIVE_SPEED_Y => get(AIR_SPEED_Y_STABLE) * 1.75,
        GROUND_BRAKE => ret / 3.0,
        TREAD_JUMP_SPEED_Y_MUL => 1.0,
        // the short footstool's share of the full one's height, not speed (live_jump_speed)
        TREAD_MINI_JUMP_SPEED_Y_MUL => 0.5,
        // the faster of dash and run is the run, the slower is the dash. foxtrotting (re-dashing, `re_dash_frame`) is
        // control and pivots, running is speed, and the player picks one
        DASH_SPEED => ret.min(get(RUN_SPEED_MAX)),
        RUN_SPEED_MAX => ret.max(get(DASH_SPEED)),
        _ => ret
    }
}

// claude code: the speeds the game works out once, at load, worked out live from the current values. None for any other param
// - footstool jumps (0x6f23e8): full = the fighter's jump speed, short = the speed that reaches its mul (universal_param) of the
//   full one's height. height grows with speed squared, so it's the jump formula below, solved for the scaled height
// - jumps (0x6f21d0): sqrt(2 x gravity x height) + gravity / 2, for a fighter whose height or gravity a slot, Monado Art
//   or rand_stats can change
unsafe fn live_jump_speed(boma: &mut BattleObjectModuleAccessor, param_type: u64) -> Option<f32> {
    let height = match param_type {
        TREAD_JUMP_SPEED_Y => return Some(WorkModule::get_param_float(boma, JUMP_SPEED_Y, 0)),
        TREAD_MINI_JUMP_SPEED_Y => {
            let full = WorkModule::get_param_float(boma, TREAD_JUMP_SPEED_Y, 0);
            let height_mul = WorkModule::get_param_float(boma, TREAD_MINI_JUMP_SPEED_Y_MUL, 0);
            let half_gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0) * 0.5;
            return Some((full - half_gravity) * height_mul.sqrt() + half_gravity);
        },
        JUMP_SPEED_Y => hash40("jump_y"),
        MINI_JUMP_SPEED_Y => hash40("mini_jump_y"),
        JUMP_AERIAL_SPEED_Y => hash40("jump_aerial_y"),
        _ => return None
    };
    if !config::has_params(boma) && !modes::rebuilds_jumps(boma) {
        return None;
    }
    let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
    let height = WorkModule::get_param_float(boma, height, 0);
    Some((2.0 * gravity * height).sqrt() + gravity * 0.5)
}

static INT_SEARCH_CODE: &[u8] = &[
    0x00, 0x1c, 0x40, 0xf9, 0x08, 0x00, 0x40, 0xf9, 0x03, 0x11, 0x40, 0xf9,
];

static FLOAT_SEARCH_CODE: &[u8] = &[
    0x00, 0x1c, 0x40, 0xf9, 0x08, 0x00, 0x40, 0xf9, 0x03, 0x19, 0x40, 0xf9,
];

// claude code: skyline exports every hook by its function name, and lib_paramconfig exports its own
// get_param_int_hook / get_param_float_hook. with the same names, the loader can hand Divergence lib_paramconfig's
// functions when Divergence installs its hooks, and the match load hangs. so Divergence's names carry a _divergence suffix
#[skyline::hook(offset = INT_OFFSET)]
pub unsafe fn get_param_int_hook_divergence(module_accessor: u64, param_type: u64, param_hash: u64) -> i32 {
    let ret = original!()(module_accessor, param_type, param_hash);
    let boma = &mut *(*((module_accessor as *mut u64).offset(1)) as *mut BattleObjectModuleAccessor);
    // claude code: an airborne footstooled foe never recovers before landing, on every slot (general_statuses/footstool.rs)
    if param_hash == 0 && param_type == TREAD_FALL_RECOVERY_FRAME && boma.is_fighter() {
        return 999999;
    }
    // claude code: the fighter's own params, on Divergence's slots (src/config)
    if let Some(config::Param::Int(value)) = config::slot_param(boma, param_type, param_hash) {
        return value;
    }
    if param_hash == 0 && param_type == WALL_JUMP_TYPE && boma.is_fighter() {
        return 1;
    }
    // claude code: Byleth's up special, their tether, has no wall limit either (general_statuses/walljump.rs)
    if param_type == PARAM_SPECIAL_HI && param_hash == WALL_HIT_MAX && boma.is_fighter() && boma.kind() == *FIGHTER_KIND_MASTER {
        return 999999;
    }
    // claude code: a tether's landing lag is divided by 1.5 too
    if param_type == COMMON && param_hash == AIR_LASSO_LANDING_FRAME {
        return (ret as f32 / 1.75).round() as i32;
    }
    ret
}

// float param hook: applies Divergence's slot params, vl params and global overrides
#[skyline::hook(offset = FLOAT_OFFSET)]
pub unsafe fn get_param_float_hook_divergence(module_accessor: u64, param_type: u64, param_hash: u64) -> f32 {
    let ret = original!()(module_accessor, param_type, param_hash);
    let boma = &mut *(*((module_accessor as *mut u64).offset(1)) as *mut BattleObjectModuleAccessor);
    // claude code: the fighter's own params, on Divergence's slots (src/config). a vl param is final; a
    // fighter attribute (param_hash 0) still goes through everything below, universal rules included
    let ret = match config::slot_param(boma, param_type, param_hash) {
        Some(config::Param::Float(value)) if param_hash != 0 => return value,
        Some(config::Param::Float(value)) => value,
        _ => ret
    };
    if param_hash == 0 {
        match param_type {
            LANDING_ATTACK_AIR_FRAME_N | LANDING_ATTACK_AIR_FRAME_F | LANDING_ATTACK_AIR_FRAME_B
            | LANDING_ATTACK_AIR_FRAME_HI | LANDING_ATTACK_AIR_FRAME_LW => return ret / 1.75,
            LANDING_FRAME | LANDING_FRAME_LIGHT => return 3.0,
            // claude code: bigger footstool boxes. the game copies the size once, as it builds the fighter (0x6079d0)
            TREAD_RANGE_W | TREAD_RANGE_H => return ret * 1.75,
            _ => {}
        }
        if !boma.is_fighter() {
            return ret;
        }
        if let Some(speed) = live_jump_speed(boma, param_type) {
            return speed;
        }
        // claude code: wall jumps off a tether are weaker, both ways
        if matches!(param_type, PASSIVE_WALL_JUMP_X_SPEED | PASSIVE_WALL_JUMP_Y_SPEED)
        && crate::fighters::common::general_statuses::walljump::is_tether_wall_jump(boma) {
            return ret / 1.75;
        }
        // claude code: rand_stats' roll, then the universal rules, then the Monado Art that's on (modes)
        let original = original!();
        let fighter = boma as *mut BattleObjectModuleAccessor;
        let get = |hash| modes::rand_stats::rand_stat(&mut *fighter, hash, match config::slot_param(fighter, hash, 0) {
            Some(config::Param::Float(value)) => value,
            _ => original(module_accessor, hash, 0)
        });
        let ret = modes::rand_stats::rand_stat(boma, param_type, ret);
        let ret = universal_param(param_type, ret, get);
        return modes::monado_arts::monado_param(boma, param_type, ret);
    }
    if param_type != COMMON {
        return ret;
    }
    // claude code: an inescapable hit (autolink or set knockback) zeroes the foe's SDI, ASDI and DI
    // strength until its knockback ends (general_statuses/damage.rs)
    if matches!(param_hash, HIT_STOP_DELAY_FLICK_MUL | HIT_STOP_DELAY_AUTO_MUL | DAMAGE_FLY_CORRECTION_MAX)
    && crate::fighters::common::general_statuses::damage::is_inescapable(boma) {
        return 0.0;
    }
    // claude code: Monado Arts' Shield art, on the common shield size and regen (modes)
    if boma.is_fighter() {
        return modes::monado_arts::monado_common_param(boma, param_hash, ret);
    }
    ret
}

// claude code: the hooks go in once the game loads its common nro, after every plugin has started.
// lib_paramconfig hooks these same functions when it starts, so Divergence's hooks always end up outside
// its: they see each moveset's edited stats, and Divergence's universal values (landing lag, wall jumps,
// traction, fast fall) hold on every slot
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name != "common" {
        return;
    }
    unsafe {
        let text_ptr = getRegionAddress(Region::Text) as *const u8;
        let text_size = (getRegionAddress(Region::Rodata) as usize) - (text_ptr as usize);
        let text = std::slice::from_raw_parts(text_ptr, text_size);
        // byte search: index of needle in haystack
        if let Some(offset) = text.windows(INT_SEARCH_CODE.len()).position(|window| window == INT_SEARCH_CODE) {
            INT_OFFSET = offset;
        }
        // byte search: index of needle in haystack
        if let Some(offset) = text.windows(FLOAT_SEARCH_CODE.len()).position(|window| window == FLOAT_SEARCH_CODE) {
            FLOAT_OFFSET = offset;
        }
    }
    skyline::install_hooks!(
        get_param_int_hook_divergence,
        get_param_float_hook_divergence
    );
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
