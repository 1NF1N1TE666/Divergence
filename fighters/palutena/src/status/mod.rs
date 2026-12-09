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
// Lightweight's timers live in statics, so they are cleared here
pub unsafe extern "C" fn reset(fighter: &mut L2CFighterCommon) {
    super_speed::reset(fighter.module_accessor);
    lightweight::reset(fighter.module_accessor);
}

// a status script that does nothing
unsafe extern "C" fn no_script(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// claude code: a side special custom that is its own status: pre, main and end are the custom's, and every
// other script the side special had (Explosive Flame's init, exec, ...) does nothing
pub unsafe fn own_status(fighter: &mut L2CFighterCommon, special: Special, status: i32, pre: *const (), main: *const (), end: *const ()) {
    let others = [
        *LUA_SCRIPT_STATUS_FUNC_INIT_STATUS, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, *LUA_SCRIPT_STATUS_FUNC_EXEC_STOP,
        *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS_POST, *LUA_SCRIPT_STATUS_FUNC_EXIT_STATUS, *LUA_SCRIPT_STATUS_FUNC_MAP_CORRECTION,
        *LUA_SCRIPT_STATUS_FUNC_FIX_CAMERA, *LUA_SCRIPT_STATUS_FUNC_FIX_POS_SLOW, *LUA_SCRIPT_STATUS_FUNC_CHECK_DAMAGE,
        *LUA_SCRIPT_STATUS_FUNC_CHECK_ATTACK, *LUA_SCRIPT_STATUS_FUNC_ON_CHANGE_LR, *LUA_SCRIPT_STATUS_FUNC_LEAVE_STOP,
        *LUA_SCRIPT_STATUS_FUNC_NOTIFY_EVENT_GIMMICK, *LUA_SCRIPT_STATUS_FUNC_CALC_PARAM,
    ];
    for line in others {
        let current = fighter.sv_get_status_func(&status.into(), &line.into());
        if current.val_type == smash::lib::L2CValueType::Pointer {
            config::custom_status(fighter, special, status, line, no_script as *const ());
        }
    }
    config::custom_status(fighter, special, status, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, pre);
    config::custom_status(fighter, special, status, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, main);
    config::custom_status(fighter, special, status, *LUA_SCRIPT_STATUS_FUNC_STATUS_END, end);
}

// the usual pre of a side special: kinetics and ground handling are set by main
pub unsafe extern "C" fn side_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        *FIGHTER_STATUS_ATTR_START_TURN as u32,
        *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S as u32,
        0
    );
    0.into()
}

// this fighter's entry, 0 to 7, for per-fighter state kept in statics
pub unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize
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

// the usual pre of an up special (Ultimate's Warp pre): kinetics and ground handling are set by main
pub unsafe extern "C" fn up_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_KEEP | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        0,
        *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI as u32,
        0
    );
    0.into()
}

// the usual pre of a down special (Ultimate's Counter pre): kinetics and ground handling are set by main
pub unsafe extern "C" fn down_special_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        0,
        *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW as u32,
        0
    );
    0.into()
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
