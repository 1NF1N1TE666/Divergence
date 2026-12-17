use super::*;
use config::Special;

unsafe extern "C" fn double_spring(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::custom_number(boma, Special::Up) != 2 {
        return;
    }
    if !WorkModule::is_flag(boma, *FIGHTER_SONIC_INSTANCE_WORK_FLAG_SPECIAL_HI_FALL) {
        VarModule::set_int(fighter.battle_object, vars::sonic::instance::SPRINGS_USED, 0);
        return;
    }
    let status = StatusModule::status_kind(boma);
    let used = VarModule::get_int(fighter.battle_object, vars::sonic::instance::SPRINGS_USED);
    if status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_HI_JUMP && used == 0 {
        VarModule::set_int(fighter.battle_object, vars::sonic::instance::SPRINGS_USED, 1);
        return;
    }
    let free = (status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_HI_JUMP && CancelModule::is_enable_cancel(boma))
        || [*FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL, *FIGHTER_STATUS_KIND_JUMP_AERIAL].contains(&status);
    if used == 1 && free && boma.is_cat_flag(Cat1::SpecialHi) {
        VarModule::set_int(fighter.battle_object, vars::sonic::instance::SPRINGS_USED, 2);
        StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_SPECIAL_HI, true);
    }
}

unsafe extern "C" fn auto_spin(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if StatusModule::status_kind(boma) != *FIGHTER_SONIC_STATUS_KIND_SPECIAL_LW_HOLD
        || config::custom_number(boma, Special::Down) != 2
        || !ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL)
        || fighter.global_table[globals::CURRENT_FRAME].get_i32() % 4 != 3 {
        return;
    }
    let speed = WorkModule::get_float(boma, *FIGHTER_SONIC_STATUS_SPECIAL_LW_HOLD_WORK_FLOAT_ROT_SPEED);
    let add = WorkModule::get_param_float(boma, hash40("param_special_lw"), hash40("special_lw_trigger_rot_add"));
    let max = WorkModule::get_param_float(boma, hash40("param_special_lw"), hash40("special_lw_rot_speed_max"));
    WorkModule::set_float(boma, (speed + add).min(max), *FIGHTER_SONIC_STATUS_SPECIAL_LW_HOLD_WORK_FLOAT_ROT_SPEED);
}

unsafe extern "C" fn burning_flames(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    let status = StatusModule::status_kind(boma);
    if ![*FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD, *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD_JUMP, *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_DASH, *FIGHTER_SONIC_STATUS_KIND_SPIN_JUMP].contains(&status)
        || config::custom_number(boma, Special::Side) != 3
        || acmd::specials::from_spin_charge(boma) {
        return;
    }
    let held = status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD || status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD_JUMP;
    let (every, size) = if held { (12, 1.5) } else { (4, 2.0) };
    if fighter.global_table[globals::CURRENT_FRAME].get_i32() % every == 0 {
        EFFECT(fighter, Hash40::new("sys_damage_fire"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, size, 5, 5, 5, 0, 0, 0, true);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, double_spring);
    agent.on_line(Main, auto_spin);
    agent.on_line(Main, burning_flames);
}
