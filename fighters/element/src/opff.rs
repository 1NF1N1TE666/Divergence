use super::*;
use globals::*;

unsafe fn aegis_lock(boma: &mut BattleObjectModuleAccessor) {
    if config::has_edit(boma, "aegis_lock") {
        boma.off_flag(*FIGHTER_ELEMENT_INSTANCE_WORK_ID_FLAG_ENABLE_CHANGE);
    }
}

unsafe extern "C" fn element_frame(fighter: &mut L2CFighterCommon) {
    aegis_lock(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, element_frame);
}
