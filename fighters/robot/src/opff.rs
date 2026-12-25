use super::*;
use globals::*;

const BURNER_ENERGY_MAX: u64 = 0x10a36a7385;

unsafe extern "C" fn robot_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::has_live_edit(boma, "perma_fuel") {
        let max = WorkModule::get_param_float(boma, hash40("param_special_hi"), BURNER_ENERGY_MAX);
        boma.set_float(max, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLOAT_BURNER_ENERGY_VALUE);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, robot_frame);
}
