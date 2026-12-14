use super::*;
use globals::*;
use config::Special;

// claude code: Rocket Jump (Sm4sh up custom 3). A blast under her launches her, then helpless fall. Sm4sh's motions,
// ported into romfs: special_hi3_start (11 frames), special_hi3 / special_air_hi3 (64 frames, the blast box on its
// frame 1 in acmd/specials.rs). Speeds are Sm4sh's (sheet group 15, Custom2 column, rows 30-38)
pub unsafe fn rocket_jump(fighter: &mut L2CFighterCommon) {
    own_status(fighter, Special::Up, *FIGHTER_STATUS_KIND_SPECIAL_HI, up_special_pre as *const (), rocket_main as *const (), rocket_end as *const ());
}

const START: i32 = 11;
// startup: ground speed x0.35; air fall speed x0.15 under gravity x0.2
const START_MUL_X_GROUND: f32 = 0.35;
const START_MUL_Y_AIR: f32 = 0.15;
const START_GRAVITY_MUL: f32 = 0.2;
const FIRE_Y_GROUND: f32 = 3.3;
// sheet row 34 (0.95) is the air launch as a share of the ground one: 3.3 x 0.95
const FIRE_Y_AIR: f32 = FIRE_Y_GROUND * 0.95;
// air control in flight: half the fighter's air acceleration, her usual top air speed
const ACCEL_MUL: f32 = 0.5;
const MAX_MUL: f32 = 1.0;
const LANDING: f32 = 38.0;
// Sm4sh helpless air speed x0.8, Ultimate raised Warp's to x1.0: same ratio here
const FALL_X_MUL: f32 = 1.0;

#[derive(Clone, Copy, PartialEq)]
enum Phase { Start, Flight }

#[derive(Clone, Copy)]
struct Rocket { phase: Phase, timer: i32, speed: f32 }

static mut ROCKETS: [Rocket; 8] = [Rocket { phase: Phase::Start, timer: 0, speed: 0.0 }; 8];

// this fighter's rocket state
unsafe fn rocket(boma: *mut BattleObjectModuleAccessor) -> &'static mut Rocket {
    &mut ROCKETS[entry(boma)]
}

// startup motion and speeds for the situation. inherit: keep the frame (walked off or landed mid-startup)
unsafe fn start_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    let motion = if ground {"special_hi3_start"} else {"special_air_hi3_start"};
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP} else {*GROUND_CORRECT_KIND_AIR}));
    if inherit {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    }
    let (vx, vy) = speed(fighter);
    if ground {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, if inherit {vx} else {vx * START_MUL_X_GROUND}, 0.0, brake, 0.0, 0.0);
    } else {
        let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
        let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
        stop_energy(fighter, vx, if inherit {vy} else {vy * START_MUL_Y_AIR}, 0.0, gravity * START_GRAVITY_MUL, fall);
    }
}

// status main: startup for the situation, then the loop
unsafe extern "C" fn rocket_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    *rocket(boma) = Rocket { phase: Phase::Start, timer: 0, speed: 0.0 };
    start_motion(fighter, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(rocket_main_loop as *const () as _))
}

// status main loop: startup, blast launch, then helpless fall
unsafe extern "C" fn rocket_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let state = rocket(boma);
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    if state.phase == Phase::Start {
        if !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma) {
            start_motion(fighter, true);
        }
        state.timer += 1;
        if state.timer >= START {
            let vx = speed(fighter).0;
            *state = Rocket { phase: Phase::Flight, timer: 0, speed: vx };
            MotionModule::change_motion(boma, Hash40::new(if ground {"special_hi3"} else {"special_air_hi3"}), 0.0, 1.0, false, 0.0, false, false);
            launch(fighter, vx, if ground {FIRE_Y_GROUND} else {FIRE_Y_AIR});
        }
        return 0.into();
    }
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 0.into();
    }
    state.timer += 1;
    if ground && state.timer > 2 {
        landing_special(fighter, LANDING);
        return 0.into();
    }
    let stick = ControlModule::get_stick_x(boma);
    let max = WorkModule::get_param_float(boma, hash40("air_speed_x_stable"), 0) * MAX_MUL;
    if stick.abs() > 0.1 {
        let mul = WorkModule::get_param_float(boma, hash40("air_accel_x_mul"), 0);
        let add = WorkModule::get_param_float(boma, hash40("air_accel_x_add"), 0);
        state.speed += (stick * mul + stick.signum() * add) * ACCEL_MUL;
    } else {
        let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
        state.speed -= state.speed.signum() * brake.min(state.speed.abs());
    }
    state.speed = state.speed.clamp(-max, max);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, state.speed, 0.0);
    if MotionModule::is_end(boma) {
        fall_special(fighter, LANDING, FALL_X_MUL);
    }
    0.into()
}

// status end: clears the rocket state
unsafe extern "C" fn rocket_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    for effect in ["palutena_gliderjump_blue", "sys_flyroll_smoke"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
    0.into()
}
