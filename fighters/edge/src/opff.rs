use super::*;
use globals::*;

unsafe extern "C" fn edge_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::has_live_edit(boma, "perma_wing") {
        boma.set_float(0.0, *FIGHTER_EDGE_INSTANCE_WORK_ID_FLOAT_ONE_WINGED_DEACTIVATE_POINT);
    }
    let boma = fighter.boma();
    if config::has_lone_edit(boma, "no_wing", "perma_wing") {
        boma.off_flag(*FIGHTER_EDGE_INSTANCE_WORK_ID_FLAG_SUDDEN_DEATH);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, edge_frame);
}
