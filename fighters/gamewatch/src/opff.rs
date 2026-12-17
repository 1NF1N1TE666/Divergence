use super::*;
use globals::*;
use config::Special;

unsafe extern "C" fn extreme_judge_rng(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Side) != 2 {
        return;
    }
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_S {
        WorkModule::set_int(boma, *FIGHTER_GAMEWATCH_PANEL_KIND_5, *FIGHTER_GAMEWATCH_INSTANCE_WORK_ID_INT_SPECIAL_S_PREV_KIND);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, extreme_judge_rng);
}
