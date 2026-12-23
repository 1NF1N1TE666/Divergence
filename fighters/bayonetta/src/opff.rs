use super::*;
use globals::*;
use crate::fighters::common::modes::witch_time::witch_level;

unsafe fn min_witch_time(boma: &mut BattleObjectModuleAccessor) {
    if witch_level(boma) != Some(config::Level::Min) {
        return;
    }
    let min = WorkModule::get_param_float(boma, hash40("param_special_lw"), hash40("base_slow_frame_min"));
    if boma.get_float(*FIGHTER_BAYONETTA_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_SLOW_TIME) > min {
        boma.set_float(min, *FIGHTER_BAYONETTA_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_SLOW_TIME);
    }
}

unsafe extern "C" fn bayonetta_frame(fighter: &mut L2CFighterCommon) {
    min_witch_time(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, bayonetta_frame);
}
