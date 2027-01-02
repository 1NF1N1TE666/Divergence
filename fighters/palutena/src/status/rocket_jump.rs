use super::*;
use globals::*;
use config::Special;

// claude code: Rocket Jump (Sm4sh up custom 3). A blast under her launches her, then helpless fall. Sm4sh's motions,
// ported into romfs: special_hi3_start (11 frames), special_hi3 / special_air_hi3 (64 frames, the blast box on its
// frame 1 in acmd/specials.rs). Speeds are Sm4sh's (sheet group 15, Custom2 column, rows 30-38)
pub unsafe fn rocket_jump(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Up, *FIGHTER_STATUS_KIND_SPECIAL_HI, up_special_pre as *const (), rocket_main as *const (), rocket_end as *const ());
}

// the move's phases
const PHASE_START: i32 = 0;
const PHASE_FLIGHT: i32 = 1;

// startup motion and speeds for the situation. inherit: keep the frame (walked off or landed mid-startup)
unsafe fn start_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    start_pose(fighter, "special_hi3_start", "special_air_hi3_start", inherit);
    let (vx, vy) = speed(fighter);
    if ground {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, if inherit {vx} else {vx * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::START_MUL_X_GROUND)}, 0.0, brake, 0.0, 0.0);
    } else {
        let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
        let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
        stop_energy(fighter, vx, if inherit {vy} else {vy * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::START_MUL_Y_AIR)}, 0.0, gravity * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::START_GRAVITY_MUL), fall);
    }
}

// status main: startup for the situation, then the loop
unsafe extern "C" fn rocket_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    set_phase(fighter, PHASE_START);
    start_motion(fighter, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(rocket_main_loop as *const () as _))
}

// status main loop: startup, blast launch, then helpless fall
unsafe extern "C" fn rocket_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    if phase(fighter) == PHASE_START {
        if is_situation_changed(boma) {
            start_motion(fighter, true);
        }
        if count_frame(fighter) >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::ROCKET_JUMP_START) {
            let vx = speed(fighter).0;
            set_phase(fighter, PHASE_FLIGHT);
            VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, vx);
            MotionModule::change_motion(boma, Hash40::new(if ground {"special_hi3"} else {"special_air_hi3"}), 0.0, 1.0, false, 0.0, false, false);
            launch(fighter, vx, if ground {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FIRE_Y_GROUND)} else {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FIRE_Y_AIR)});
        }
        return 0.into();
    }
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 0.into();
    }
    if count_frame(fighter) > 2 && ground {
        landing_special(fighter, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ROCKET_JUMP_LANDING));
        return 0.into();
    }
    let stick = ControlModule::get_stick_x(boma);
    let max = WorkModule::get_param_float(boma, hash40("air_speed_x_stable"), 0) * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::MAX_MUL);
    let mut speed_x = VarModule::get_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED);
    if stick.abs() > 0.1 {
        let mul = WorkModule::get_param_float(boma, hash40("air_accel_x_mul"), 0);
        let add = WorkModule::get_param_float(boma, hash40("air_accel_x_add"), 0);
        speed_x += (stick * mul + stick.signum() * add) * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ACCEL_MUL);
    } else {
        let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
        speed_x -= speed_x.signum() * brake.min(speed_x.abs());
    }
    speed_x = speed_x.clamp(-max, max);
    VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, speed_x);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, speed_x, 0.0);
    if MotionModule::is_end(boma) {
        fall_special(fighter, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ROCKET_JUMP_LANDING), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ROCKET_JUMP_FALL_X_MUL));
    }
    0.into()
}

// status end: rocket effects off
unsafe extern "C" fn rocket_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    for effect in ["palutena_gliderjump_blue", "sys_flyroll_smoke"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
    0.into()
}
