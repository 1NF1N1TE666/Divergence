use super::*;
use globals::*;

#[skyline::from_offset(0x8dc160)]
extern "C" fn add_limit(amount: f32, boma: *mut BattleObjectModuleAccessor, is_charge: bool);

unsafe fn perma_limit(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_limit") {
        return;
    }
    if boma.is_flag(*FIGHTER_CLOUD_INSTANCE_WORK_ID_FLAG_LIMIT_BREAK) {
        let frame = WorkModule::get_param_int(boma, hash40("param_special_lw"), hash40("limit_break_clear_frame"));
        boma.set_int(frame, *FIGHTER_CLOUD_INSTANCE_WORK_ID_INT_LIMIT_BREAK_CLEAR_FRAME);
    } else if !boma.is_flag(*FIGHTER_CLOUD_INSTANCE_WORK_ID_FLAG_LIMIT_BREAK_SPECIAL) {
        add_limit(100.0, boma, false);
    }
}

unsafe extern "C" fn cloud_frame(fighter: &mut L2CFighterCommon) {
    perma_limit(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, cloud_frame);
}
