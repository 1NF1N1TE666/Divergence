use super::*;
use globals::*;

unsafe fn perma_wing(boma: &mut BattleObjectModuleAccessor) {
    if config::has_live_edit(boma, "perma_wing") {
        boma.set_float(999.0, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_ACTIVATE_POINT);
        boma.set_float(0.0, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT);
    }
}

unsafe extern "C" fn edge_frame(fighter: &mut L2CFighterCommon) {
    perma_wing(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, edge_frame);
}
