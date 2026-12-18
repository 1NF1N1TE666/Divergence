use super::*;
use globals::*;
use config::{Param, Special};

// claude code: Lightweight (Sm4sh down custom 2). A short pose (Sm4sh's special_lw2 / special_air_lw2 motions, 70
// frames at rate 0.5 in acmd/specials.rs) that starts a timed buff: faster ground and air movement, higher jumps,
// slower fall, 1.1x damage taken. When it runs out she is slowed for 300 frames, then the move waits 300 more.
// Numbers: 1NF1N1TE's sheet group 16 (Down B), Custom1 column, rows 17-45. The stats change through the fighter's
// own attributes (params() below, asked by the get_param hook), so every status that reads them sees the change
pub unsafe fn lightweight(fighter: &mut L2CFighterCommon) {
    own_status(fighter, Special::Down, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_special_pre as *const (), light_main as *const (), light_end as *const ());
}

// buff: 720 frames (row 19), counted from the pose's first frame, plus the 35-frame pose itself (SSBWiki measured 755)
const BUFF: i32 = 720 + 35;
const SLOW: i32 = 300;
const COOLDOWN: i32 = 300;
// the anim frame Sm4sh's start effect plays on: the buff starts there
const START_FRAME: f32 = 2.0;
// startup: speed x0.8 both ways (rows 20, 21)
const START_MUL_X: f32 = 0.8;
const START_MUL_Y: f32 = 0.8;
// row 17; row 18 (knockback taken) is 1.0, so reaction is left alone
const DAMAGE_MUL: f32 = 1.1;

// rows 23-41 on her own attributes. Row 31 (unlabelled, 1.3) is read as double jump height and rows 38-39
// (unlabelled, 1.3) as air acceleration: GUESSED from their place next to the jump and air rows. Rows 40-41 (1.3)
// are not known and not applied. Fast fall (row 34, 1.5) is left to Divergence's rule: fall speed x1.6
const BUFF_STATS: &[(&str, f32)] = &[
    ("walk_speed_max", 1.5),
    ("dash_speed", 1.5),
    ("run_accel_mul", 1.3),
    ("run_accel_add", 1.3),
    ("run_speed_max", 1.5),
    ("jump_speed_x_max", 1.5),
    ("air_speed_y_stable", 0.8),
    ("air_speed_x_stable", 1.7),
    ("air_accel_x_mul", 1.3),
    ("air_accel_x_add", 1.3),
];
// jump heights (rows 29, 30, 31). Jumps read a launch speed worked out from the height once at load, so the
// speed is raised to reach the new height: (speed - gravity / 2) x sqrt(mul) + gravity / 2
const BUFF_JUMPS: &[(&str, f32)] = &[
    ("jump_speed_y", 1.25),
    ("mini_jump_speed_y", 1.25),
    ("jump_aerial_speed_y", 1.3),
];
// rows 43-45: walk and run x0.5, air speed x0.7
const SLOW_STATS: &[(&str, f32)] = &[
    ("walk_speed_max", 0.5),
    ("dash_speed", 0.5),
    ("run_speed_max", 0.5),
    ("air_speed_x_stable", 0.7),
];

#[derive(Clone, Copy)]
struct Light { buff: i32, slow: i32, cooldown: i32, started: bool }

static mut LIGHTS: [Light; 8] = [Light { buff: 0, slow: 0, cooldown: 0, started: false }; 8];

// this fighter's Lightweight state
unsafe fn light(boma: *mut BattleObjectModuleAccessor) -> &'static mut Light {
    &mut LIGHTS[entry(boma)]
}

// true on the ground
unsafe fn grounded(fighter: &mut L2CFighterCommon) -> bool {
    fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND
}

// pose motion and speeds for the situation. inherit: keep the frame and speeds (walked off or landed mid-pose)
unsafe fn pose(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let motion = if ground {"special_lw2"} else {"special_air_lw2"};
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP} else {*GROUND_CORRECT_KIND_AIR}));
    if inherit {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    }
    let (vx, vy) = speed(fighter);
    let (vx, vy) = if inherit {(vx, vy)} else {(vx * START_MUL_X, vy * START_MUL_Y)};
    if ground {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, vx, 0.0, brake, 0.0, 0.0);
    } else {
        let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
        let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
        let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
        stop_energy(fighter, vx, vy, brake, gravity, fall);
    }
}

// status main: pose for the situation, then the loop
unsafe extern "C" fn light_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let state = light(boma);
    if state.buff > 0 || state.slow > 0 || state.cooldown > 0 {
        let next = if grounded(fighter) {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL};
        fighter.change_status(next.into(), false.into());
        return 0.into();
    }
    state.started = false;
    pose(fighter, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(light_main_loop as *const () as _))
}

// status main loop: the pose, then wait or fall when it ends
unsafe extern "C" fn light_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let state = light(boma);
    if !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma) {
        pose(fighter, true);
    }
    if !state.started && MotionModule::frame(boma) >= START_FRAME {
        state.started = true;
        state.buff = BUFF;
        DamageModule::set_damage_mul(boma, DAMAGE_MUL);
    }
    if MotionModule::is_end(boma) {
        let next = if grounded(fighter) {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL};
        fighter.change_status(next.into(), false.into());
    }
    0.into()
}

// the start's rising streaks and wand trace end with the move
unsafe extern "C" fn light_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("sys_spirits_up"), false, false);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
    0.into()
}

// Sm4sh's twinkle loop during the buff (LightweightTwinkle): a star every few frames, closer together while she moves
const STAR_MOVING: i32 = 4;
const STAR_STILL: i32 = 16;
const STAR_SPEED: f32 = 0.3;

// claude code: one star near her body, two gold to one blue, put in the world so she leaves it behind
unsafe fn star(boma: *mut BattleObjectModuleAccessor, count: i32) {
    let (effect, scale) = if count % 3 == 0 {("palutena_escape_twinkle", 0.8)} else {("palutena_star_gold", 0.9)};
    let pos = *PostureModule::pos(boma);
    let x = app::sv_math::rand(hash40("fighter"), 13) as f32 - 6.0;
    let y = app::sv_math::rand(hash40("fighter"), 17) as f32 + 2.0;
    EffectModule::req(boma, Hash40::new(effect), &Vector3f{x: pos.x + x, y: pos.y + y, z: pos.z}, &Vector3f{x: 0.0, y: 0.0, z: 0.0}, scale, 0, -1, false, 0);
}

// every frame: counts down the buff, slowdown and cooldown
pub unsafe extern "C" fn timers(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let state = light(boma);
    if state.buff <= 0 && state.slow <= 0 && state.cooldown <= 0 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if [*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_ENTRY, *FIGHTER_STATUS_KIND_STANDBY].contains(&status) {
        *state = Light { buff: 0, slow: 0, cooldown: 0, started: false };
        DamageModule::set_damage_mul(boma, 1.0);
        return;
    }
    if state.buff > 0 {
        let (vx, vy) = speed(fighter);
        let every = if vx.abs() + vy.abs() > STAR_SPEED {STAR_MOVING} else {STAR_STILL};
        if state.buff % every == 0 {
            star(boma, state.buff / every);
        }
        state.buff -= 1;
        DamageModule::set_damage_mul(boma, if state.buff > 0 {DAMAGE_MUL} else {1.0});
        if state.buff == 0 {
            state.slow = SLOW;
        }
    } else if state.slow > 0 {
        state.slow -= 1;
        if state.slow == 0 {
            state.cooldown = COOLDOWN;
        }
    } else {
        state.cooldown -= 1;
    }
}

// a training reset or a new match: buff, slowdown and cooldown gone
pub unsafe fn reset(boma: *mut BattleObjectModuleAccessor) {
    *light(boma) = Light { buff: 0, slow: 0, cooldown: 0, started: false };
    DamageModule::set_damage_mul(boma, 1.0);
}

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
    let state = light(owner);
    if state.buff > 0 {
        if let Some((_, mul)) = BUFF_JUMPS.iter().find(|(name, _)| hash40(name) == param_type) {
            let gravity = base(owner, hash40("air_accel_y"));
            let speed = base(owner, param_type);
            return Some(Param::Float((speed - gravity * 0.5) * mul.sqrt() + gravity * 0.5));
        }
    }
    let table = if state.buff > 0 {BUFF_STATS} else if state.slow > 0 {SLOW_STATS} else {return None};
    let (_, mul) = table.iter().find(|(name, _)| hash40(name) == param_type)?;
    Some(Param::Float(base(owner, param_type) * mul))
}
