// Jigglypuff's per-frame code: Wakie Wakie's ending lag.

use super::*;
use globals::*;

// claude code: Wakie Wakie's windboxes count as hits, so Rest's hit-cancel (hit frame + hit_cancel_frame)
// would end the move early after the blast. The hit flag is kept off for the whole move, so it always
// plays its full ending lag. The blast at F186 + 184 lands past the motion's end anyway.
unsafe extern "C" fn wakie_no_hit_cancel(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_LW)
    || config::custom_number(boma, Special::Down) != 3 {
        return;
    }
    WorkModule::off_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_LW_FLAG_HIT);
    WorkModule::off_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_LW_FLAG_HIT_CANCEL_OK);
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.on_line(Main, wakie_no_hit_cancel);
}
