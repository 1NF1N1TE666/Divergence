use super::*;
use globals::*;

unsafe fn fixed_wonder(boma: &mut BattleObjectModuleAccessor) {
    if config::has_edit(boma, "perma_wonder") {
        boma.set_int(5, *FIGHTER_BUDDY_INSTANCE_WORK_ID_INT_SPECIAL_S_REMAIN);
    } else if config::has_edit(boma, "no_wonder") {
        boma.set_int(0, *FIGHTER_BUDDY_INSTANCE_WORK_ID_INT_SPECIAL_S_REMAIN);
    }
}

unsafe extern "C" fn buddy_frame(fighter: &mut L2CFighterCommon) {
    fixed_wonder(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, buddy_frame);
}
