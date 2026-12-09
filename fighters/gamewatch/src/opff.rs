// Mr. Game & Watch's per-frame code: the Judge roll fix for the Extreme Judge custom.

use super::*;
use globals::*;
use config::Special;

// claude code: Extreme Judge only has panels 1 and 9, and Ultimate never rolls the previous panel again,
// so it would alternate 1, 9, 1, 9. Outside Judge, the "previous panel" is parked on 5 (weight 0 there),
// so every roll is a fresh 8:2 pick.
unsafe extern "C" fn extreme_judge_rng(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Side) != 2 {
        return;
    }
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_S {
        WorkModule::set_int(boma, *FIGHTER_GAMEWATCH_PANEL_KIND_5, *FIGHTER_GAMEWATCH_INSTANCE_WORK_ID_INT_SPECIAL_S_PREV_KIND);
    }
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.on_line(Main, extreme_judge_rng);
}
