use super::*;
use globals::*;

unsafe fn mon_lock(boma: &mut BattleObjectModuleAccessor) {
    if config::has_edit(boma, "mon_lock") {
        boma.off_flag(*FIGHTER_POKEMON_INSTANCE_WORK_ID_FLAG_ENABLE_SPECIAL_LW);
    }
}

unsafe extern "C" fn pfushigisou_frame(fighter: &mut L2CFighterCommon) {
    mon_lock(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, pfushigisou_frame);
}
