// Palutena statuses: shared helpers for the custom specials that run as their own status
use super::*;
use globals::*;
use config::Special;

pub mod special_n;
pub mod special_s;
pub mod angelic_missile;
pub mod super_speed;
pub mod jump_glide;
pub mod rocket_jump;
pub mod lightweight;
pub mod celestial_firework;

// installs this file's hooks
pub fn install(agent: &mut Agent) {}

// claude code: smashline on_start runs when the fighter (re)starts: a match start and a training-mode reset
// (HDR resets its meters the same way, fighters/common/src/misc.rs fighter_reset). Super Speed's cooldown and
// Lightweight's timers outlast a status, so they are cleared here
pub unsafe extern "C" fn reset(fighter: &mut L2CFighterCommon) {
    super_speed::reset(fighter);
    lightweight::reset(fighter);
}

// the pre her custom specials share (Ultimate's Warp and Counter pre): kinetics and ground handling are set by main
unsafe fn special_pre(fighter: &mut L2CFighterCommon, log_mask: i32, status_attr: i32, power_up_bit: i32) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        *GROUND_CORRECT_KIND_KEEP as u32,
        GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        false,
        *FIGHTER_TREADED_KIND_NO_REAC,
        false,
        false,
        false,
        log_mask as u64,
        status_attr as u32,
        power_up_bit as u32,
        0
    );
    0.into()
}

// a side special's pre
pub unsafe extern "C" fn side_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let log_mask = *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON;
    special_pre(fighter, log_mask, *FIGHTER_STATUS_ATTR_START_TURN, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S)
}

// an up special's pre
pub unsafe extern "C" fn up_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let log_mask = *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_KEEP | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON;
    special_pre(fighter, log_mask, 0, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI)
}

// a down special's pre
pub unsafe extern "C" fn down_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let log_mask = *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON;
    special_pre(fighter, log_mask, 0, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW)
}

// the phase the special is in (each file's PHASE_* consts)
pub unsafe fn phase(fighter: &mut L2CFighterCommon) -> i32 {
    VarModule::get_int(fighter.battle_object, vars::palutena::status::SPECIAL_PHASE)
}

// starts a phase of the special, its frames counted from 0
pub unsafe fn set_phase(fighter: &mut L2CFighterCommon, phase: i32) {
    VarModule::set_int(fighter.battle_object, vars::palutena::status::SPECIAL_PHASE, phase);
    VarModule::set_int(fighter.battle_object, vars::palutena::status::SPECIAL_FRAME, 0);
}

// counts this frame of the phase, 1 on its first
pub unsafe fn count_frame(fighter: &mut L2CFighterCommon) -> i32 {
    VarModule::inc_int(fighter.battle_object, vars::palutena::status::SPECIAL_FRAME);
    VarModule::get_int(fighter.battle_object, vars::palutena::status::SPECIAL_FRAME)
}

// true on the ground
pub unsafe fn grounded(fighter: &mut L2CFighterCommon) -> bool {
    fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND
}

// true on the frame she lands or leaves the ground mid-move
pub unsafe fn is_situation_changed(boma: *mut BattleObjectModuleAccessor) -> bool {
    !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma)
}

// the move is over: WAIT on the ground, FALL in the air
pub unsafe fn wait_or_fall(fighter: &mut L2CFighterCommon) {
    let next = if grounded(fighter) {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL};
    fighter.change_status(next.into(), false.into());
}

// plays a motion. inherit: keep the frame (landed or left the ground mid-move), otherwise it starts over
pub unsafe fn play_motion(boma: *mut BattleObjectModuleAccessor, motion: &str, rate: f32, inherit: bool) {
    if inherit {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, rate, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, rate, false, 0.0, false, false);
    }
}

// a standing startup: stops at ledges on the ground, and plays the motion for the situation
pub unsafe fn start_pose(fighter: &mut L2CFighterCommon, ground_motion: &str, air_motion: &str, inherit: bool) {
    let boma = fighter.module_accessor;
    if grounded(fighter) {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        play_motion(boma, ground_motion, 1.0, inherit);
    } else {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        play_motion(boma, air_motion, 1.0, inherit);
    }
}

// these speeds, slowed by her own traction or air brake and pulled by her own gravity
pub unsafe fn own_physics(fighter: &mut L2CFighterCommon, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    if grounded(fighter) {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, vx, 0.0, brake, 0.0, 0.0);
    } else {
        let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
        let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
        let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
        stop_energy(fighter, vx, vy, brake, gravity, fall);
    }
}

// the STOP energy (x) and, in the air, gravity (y) set to these speeds. brake slows x each frame,
// accel and limit drive y
pub unsafe fn stop_energy(fighter: &mut L2CFighterCommon, vx: f32, vy: f32, brake: f32, accel: f32, limit: f32) {
    let boma = fighter.module_accessor;
    let ground = StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND;
    KineticModule::change_kinetic(boma, if ground {*FIGHTER_KINETIC_TYPE_GROUND_STOP} else {*FIGHTER_KINETIC_TYPE_AIR_STOP});
    let reset = if ground {*ENERGY_STOP_RESET_TYPE_GROUND} else {*ENERGY_STOP_RESET_TYPE_AIR};
    sv_kinetic_energy!(reset_energy, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, reset, vx, 0.0, 0.0, 0.0, 0.0);
    sv_kinetic_energy!(set_brake, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, brake, 0.0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 10.0, 0.0);
    KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    if !ground {
        sv_kinetic_energy!(reset_energy, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, vy, 0.0, 0.0, 0.0);
        sv_kinetic_energy!(set_accel, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -accel);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, limit);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    }
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
}

// the fighter's speed now (world x, y)
pub unsafe fn speed(fighter: &mut L2CFighterCommon) -> (f32, f32) {
    let boma = fighter.module_accessor;
    (KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN), KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN))
}

// helpless fall after an up special: its landing lag and the cap on air speed (Ultimate's SPECIAL_HI_3 way)
pub unsafe fn fall_special(fighter: &mut L2CFighterCommon, landing: f32, x_mul: f32) {
    WorkModule::set_float(fighter.module_accessor, landing, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    WorkModule::set_float(fighter.module_accessor, x_mul, *FIGHTER_INSTANCE_WORK_ID_FLOAT_FALL_X_MAX_MUL);
    fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
}

// landing during an up special: helpless landing for this many frames
pub unsafe fn landing_special(fighter: &mut L2CFighterCommon, landing: f32) {
    WorkModule::set_float(fighter.module_accessor, landing, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    fighter.change_status(FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL.into(), false.into());
}

// leave the ground: air situation, air ground handling, STOP x and gravity y set to (vx, vy) with the fighter's own gravity
pub unsafe fn launch(fighter: &mut L2CFighterCommon, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), false);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
    let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
    stop_energy(fighter, vx, vy, 0.0, gravity, fall);
}

// gravity's pull and top fall speed from now on
pub unsafe fn set_gravity(fighter: &mut L2CFighterCommon, accel: f32, limit: f32) {
    sv_kinetic_energy!(set_accel, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -accel);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, limit);
}

// a fresh press of attack this frame
pub unsafe fn attack_pressed(fighter: &mut L2CFighterCommon) -> bool {
    fighter.global_table[PAD_FLAG].get_i32() & *FIGHTER_PAD_FLAG_ATTACK_TRIGGER != 0
}
