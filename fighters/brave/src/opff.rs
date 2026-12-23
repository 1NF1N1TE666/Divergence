use super::*;
use globals::*;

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

unsafe extern "C" fn brave_frame(fighter: &mut L2CFighterCommon) {
    perma_mana(fighter);
    no_mana(fighter);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, brave_frame);
}
