use super::*;
use globals::*;
use crate::fighters::common::modes::witch_time::is_min_witch;

unsafe extern "C" fn bayonetta_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_min_witch(boma) {
        return;
    }
    let min = WorkModule::get_param_float(boma, hash40("param_special_lw"), hash40("base_slow_frame_min"));
    if boma.get_float(*FIGHTER_BAYONETTA_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_SLOW_TIME) > min {
        boma.set_float(min, *FIGHTER_BAYONETTA_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_SLOW_TIME);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, bayonetta_frame);
}
