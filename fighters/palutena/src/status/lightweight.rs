use super::*;
use globals::*;
use config::{Param, Special};

// claude code: Lightweight (Sm4sh down custom 2). A short pose (Sm4sh's special_lw2 / special_air_lw2 motions, 70
// frames at rate 0.5 in acmd/specials.rs) that starts a timed buff: faster ground and air movement, higher jumps,
// slower fall, 1.1x damage taken. When it runs out she is slowed for 300 frames, then the move waits 300 more.
// Numbers: 1NF1N1TE's sheet group 16 (Down B), Custom1 column, rows 17-45. The stats change through the fighter's
// own attributes (params() below, asked by the get_param hook), so every status that reads them sees the change
pub unsafe fn lightweight(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Down, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_special_pre as *const (), light_main as *const (), light_end as *const ());
}

// rows 23-41 on her own attributes. Row 31 (unlabelled, 1.3) is read as double jump height and rows 38-39
// (unlabelled, 1.3) as air acceleration: GUESSED from their place next to the jump and air rows. Rows 40-41 (1.3)
// are not known and not applied. Fast fall (row 34, 1.5) is left to Divergence's rule: fall speed x2
const BUFF_STATS: &[(u64, f32)] = &[
    (hash40("walk_speed_max"), 1.5),
    (hash40("dash_speed"), 1.5),
    (hash40("run_accel_mul"), 1.3),
    (hash40("run_accel_add"), 1.3),
    (hash40("run_speed_max"), 1.5),
    (hash40("jump_speed_x_max"), 1.5),
    (hash40("air_speed_y_stable"), 0.8),
    (hash40("air_speed_x_stable"), 1.7),
    (hash40("air_accel_x_mul"), 1.3),
    (hash40("air_accel_x_add"), 1.3),
];
// jump heights (rows 29, 30, 31). Jumps read a launch speed worked out from the height once at load, so the
// speed is raised to reach the new height: (speed - gravity / 2) x sqrt(mul) + gravity / 2
const BUFF_JUMPS: &[(u64, f32)] = &[
    (hash40("jump_speed_y"), 1.25),
    (hash40("mini_jump_speed_y"), 1.25),
    (hash40("jump_aerial_speed_y"), 1.3),
];
// rows 43-45: walk and run x0.5, air speed x0.7
const SLOW_STATS: &[(u64, f32)] = &[
    (hash40("walk_speed_max"), 0.5),
    (hash40("dash_speed"), 0.5),
    (hash40("run_speed_max"), 0.5),
    (hash40("air_speed_x_stable"), 0.7),
];

// frames left of the buff, the slowdown and the cooldown. only one runs at a time
unsafe fn frames_left(object: *mut BattleObject) -> (i32, i32, i32) {
    (
        VarModule::get_int(object, vars::palutena::instance::LIGHTWEIGHT_BUFF),
        VarModule::get_int(object, vars::palutena::instance::LIGHTWEIGHT_SLOW),
        VarModule::get_int(object, vars::palutena::instance::LIGHTWEIGHT_COOLDOWN)
    )
}

// status main: pose for the situation, then the loop
unsafe extern "C" fn light_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if frames_left(fighter.battle_object) != (0, 0, 0) {
        wait_or_fall(fighter);
        return 0.into();
    }
    // pose motion and speeds for the situation. inherit: keep the frame and speeds (walked off or landed mid-pose)
    start_pose(fighter, "special_lw2", "special_air_lw2", false);
    let (vx, vy) = speed(fighter);
    let (vx, vy) = (vx * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::LIGHTWEIGHT_START_MUL_X), vy * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::LIGHTWEIGHT_START_MUL_Y));
    own_physics(fighter, vx, vy);
    fighter.sub_shift_status_main(L2CValue::Ptr(light_main_loop as *const () as _))
}

// status main loop: the pose, then wait or fall when it ends
unsafe extern "C" fn light_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if is_situation_changed(boma) {
        // pose motion and speeds for the situation. inherit: keep the frame and speeds (walked off or landed mid-pose)
        start_pose(fighter, "special_lw2", "special_air_lw2", true);
        let (vx, vy) = speed(fighter);
        own_physics(fighter, vx, vy);
    }
    if !VarModule::is_flag(fighter.battle_object, vars::palutena::status::LIGHTWEIGHT_STARTED) && MotionModule::frame(boma) >= VarModule::get_float(fighter.battle_object, vars::palutena::tuning::START_FRAME) {
        VarModule::on_flag(fighter.battle_object, vars::palutena::status::LIGHTWEIGHT_STARTED);
        VarModule::set_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_BUFF, VarModule::get_int(fighter.battle_object, vars::palutena::tuning::BUFF));
        DamageModule::set_damage_mul(boma, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::DAMAGE_MUL));
    }
    if MotionModule::is_end(boma) {
        wait_or_fall(fighter);
    }
    0.into()
}

// the start's rising streaks and wand trace end with the move
unsafe extern "C" fn light_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("sys_spirits_up"), false, false);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
    0.into()
}

// every frame: counts down the buff, slowdown and cooldown
pub unsafe extern "C" fn timers(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let (buff, slow, cooldown) = frames_left(fighter.battle_object);
    if (buff, slow, cooldown) == (0, 0, 0) {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if [*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_ENTRY, *FIGHTER_STATUS_KIND_STANDBY].contains(&status) {
        reset(fighter);
        return;
    }
    if buff > 0 {
        let (vx, vy) = speed(fighter);
        let every = if vx.abs() + vy.abs() > VarModule::get_float(fighter.battle_object, vars::palutena::tuning::STAR_SPEED) {VarModule::get_int(fighter.battle_object, vars::palutena::tuning::STAR_MOVING)} else {VarModule::get_int(fighter.battle_object, vars::palutena::tuning::STAR_STILL)};
        if buff % every == 0 {
            // one star near her body, two gold to one blue, put in the world so she leaves it behind
            let (effect, scale) = if (buff / every) % 3 == 0 {("palutena_escape_twinkle", 0.8)} else {("palutena_star_gold", 0.9)};
            let pos = *PostureModule::pos(boma);
            let x = app::sv_math::rand(hash40("fighter"), 13) as f32 - 6.0;
            let y = app::sv_math::rand(hash40("fighter"), 17) as f32 + 2.0;
            EffectModule::req(boma, Hash40::new(effect), &Vector3f{x: pos.x + x, y: pos.y + y, z: pos.z}, &Vector3f{x: 0.0, y: 0.0, z: 0.0}, scale, 0, -1, false, 0);
        }
        VarModule::dec_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_BUFF);
        DamageModule::set_damage_mul(boma, if buff > 1 {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::DAMAGE_MUL)} else {1.0});
        if buff == 1 {
            VarModule::set_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_SLOW, VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SLOW));
        }
    } else if slow > 0 {
        VarModule::dec_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_SLOW);
        if slow == 1 {
            VarModule::set_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_COOLDOWN, VarModule::get_int(fighter.battle_object, vars::palutena::tuning::LIGHTWEIGHT_COOLDOWN));
        }
    } else {
        VarModule::dec_int(fighter.battle_object, vars::palutena::instance::LIGHTWEIGHT_COOLDOWN);
    }
}

// a training reset or a new match: buff, slowdown and cooldown gone
pub unsafe fn reset(fighter: &mut L2CFighterCommon) {
    for timer in [vars::palutena::instance::LIGHTWEIGHT_BUFF, vars::palutena::instance::LIGHTWEIGHT_SLOW, vars::palutena::instance::LIGHTWEIGHT_COOLDOWN] {
        VarModule::set_int(fighter.battle_object, timer, 0);
    }
    DamageModule::set_damage_mul(fighter.module_accessor, 1.0);
}

// true while base() reads a param, so params() leaves that read alone
static mut READING: bool = false;

// a fighter attribute the way the game sees it without Lightweight
unsafe fn base(owner: *mut BattleObjectModuleAccessor, param: u64) -> f32 {
    READING = true;
    let value = WorkModule::get_param_float(owner, param, 0);
    READING = false;
    value
}

// asked by the get_param hook for every Palutena object (status/special_s.rs palutena_params)
pub unsafe fn params(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if READING || param_hash != 0 || boma != owner {
        return None;
    }
    let find = |table: &[(u64, f32)]| table.iter().find(|(param, _)| *param == param_type).map(|(_, mul)| *mul);
    let (stat, slow_stat, jump) = (find(BUFF_STATS), find(SLOW_STATS), find(BUFF_JUMPS));
    // most params are none of these, so the fighter's timers are read only for the ones that are
    if (stat, slow_stat, jump) == (None, None, None) || !VarModule::has_var_module((*owner).object()) {
        return None;
    }
    let (buff, slow, _) = frames_left((*owner).object());
    if buff > 0 {
        if let Some(mul) = jump {
            let gravity = base(owner, hash40("air_accel_y"));
            let speed = base(owner, param_type);
            return Some(Param::Float((speed - gravity * 0.5) * mul.sqrt() + gravity * 0.5));
        }
    }
    let mul = if buff > 0 {stat} else if slow > 0 {slow_stat} else {None}?;
    Some(Param::Float(base(owner, param_type) * mul))
}
