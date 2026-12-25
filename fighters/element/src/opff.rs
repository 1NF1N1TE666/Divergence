use super::*;
use globals::*;

unsafe extern "C" fn element_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::has_edit(boma, "aegis_lock") {
        boma.off_flag(*FIGHTER_ELEMENT_INSTANCE_WORK_ID_FLAG_ENABLE_CHANGE);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, element_frame);
}
