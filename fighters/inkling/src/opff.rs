use super::*;
use globals::*;

unsafe fn perma_ink(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !config::has_live_edit(boma, "perma_ink") {
        return;
    }
    let inkling = fighter.battle_object as *mut Fighter;
    let max = FighterSpecializer_Inkling::get_ink_max(&mut *inkling);
    if boma.get_float(*FIGHTER_INKLING_INSTANCE_WORK_ID_FLOAT_INK) < max {
        FighterSpecializer_Inkling::change_ink(&mut *inkling, max);
    }
}

unsafe fn no_ink(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::has_lone_edit(boma, "no_ink", "perma_ink")
    && config::is_in_play(boma)
    && boma.get_float(*FIGHTER_INKLING_INSTANCE_WORK_ID_FLOAT_INK) > 0.0 {
        FighterSpecializer_Inkling::change_ink(&mut *(fighter.battle_object as *mut Fighter), 0.0);
    }
}

unsafe extern "C" fn inkling_frame(fighter: &mut L2CFighterCommon) {
    perma_ink(fighter);
    no_ink(fighter);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, inkling_frame);
}
