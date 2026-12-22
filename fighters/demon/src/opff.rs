use super::*;
use globals::*;

#[skyline::from_offset(0x931ac0)]
extern "C" fn set_rage_system(boma: *mut BattleObjectModuleAccessor, enable: bool);

unsafe fn perma_rage(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_rage") {
        return;
    }
    if !boma.is_flag(*FIGHTER_DEMON_INSTANCE_WORK_ID_FLAG_ENABLE_RAGE_SYSTEM) {
        set_rage_system(boma, true);
    }
    boma.set_int(600, *FIGHTER_DEMON_INSTANCE_WORK_ID_INT_RAGE_SYSTEM_FRAME);
}

unsafe extern "C" fn demon_frame(fighter: &mut L2CFighterCommon) {
    perma_rage(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, demon_frame);
}
