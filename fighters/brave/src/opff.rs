use super::*;
use globals::*;
use crate::fighters::common::modes::hero_installs::*;

unsafe fn perma_mana(fighter: &mut L2CFighterCommon) {
    if !config::has_edit(fighter.boma(), "perma_mana") {
        return;
    }
    let max = fighter.get_float(*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLOAT_MAX_SP);
    if fighter.get_float(*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLOAT_SP) < max {
        FighterSpecializer_Brave::set_sp(&mut *(fighter.battle_object as *mut Fighter), max, false);
    }
}

unsafe fn no_mana(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::has_lone_edit(boma, "no_mana", "perma_mana")
    && config::is_in_play(boma)
    && fighter.get_float(*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLOAT_SP) > 0.0 {
        FighterSpecializer_Brave::set_sp(&mut *(fighter.battle_object as *mut Fighter), 0.0, false);
    }
}

unsafe fn cast(fighter: &mut L2CFighterCommon, command: i32) {
    let current = fighter.get_int(*FIGHTER_BRAVE_STATUS_SPECIAL_LW_START_INT_ACTIVE_COMMAND);
    fighter.set_int(command, *FIGHTER_BRAVE_STATUS_SPECIAL_LW_START_INT_ACTIVE_COMMAND);
    FighterSpecializer_Brave::special_lw_active_command(&mut *(fighter.battle_object as *mut Fighter));
    fighter.set_int(current, *FIGHTER_BRAVE_STATUS_SPECIAL_LW_START_INT_ACTIVE_COMMAND);
}

unsafe fn perma_spells(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !has_perma_install(boma) || !config::is_in_play(boma) {
        return;
    }
    for (install, command, frame, param) in [
        (OOMPH, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND12_ATTACK_UP, *FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_ATTACK_UP_FRAME, hash40("attack_up_frame")),
        (ACCELERATLE, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND11_SPEED_UP, *FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_SPEED_UP_FRAME, hash40("speed_up_frame")),
        (BOUNCE, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND13_REFLECT, *FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_REFLECT_FRAME, hash40("reflect_frame")),
    ] {
        if !is_perma_install(boma, install) {
            continue;
        }
        if fighter.get_int(frame) <= 0 {
            cast(fighter, command);
        }
        fighter.set_int(WorkModule::get_param_int(boma, hash40("param_special_lw"), param), frame);
    }
    if is_perma_install(boma, PSYCH_UP) && !fighter.is_flag(*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_CHARGE) {
        cast(fighter, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND21_CHARGE);
    }
}

unsafe extern "C" fn brave_frame(fighter: &mut L2CFighterCommon) {
    perma_mana(fighter);
    no_mana(fighter);
    perma_spells(fighter);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, brave_frame);
}
