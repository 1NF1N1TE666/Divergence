use super::*;
use globals::*;

unsafe extern "C" fn wakie_no_hit_cancel(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_LW)
    || config::custom_number(boma, Special::Down) != 3 {
        return;
    }
    WorkModule::off_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_LW_FLAG_HIT);
    WorkModule::off_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_LW_FLAG_HIT_CANCEL_OK);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, wakie_no_hit_cancel);
}
