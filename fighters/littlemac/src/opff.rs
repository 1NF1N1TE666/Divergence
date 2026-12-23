use super::*;
use globals::*;

#[skyline::from_offset(0x68cda0)]
extern "C" fn update_ko_hud(hud: u64, gauge: i32);

unsafe fn set_ko_hud(boma: &mut BattleObjectModuleAccessor, gauge: i32) {
    let manager = crate::fighters::common::function_hooks::fighter_manager();
    if manager.is_null() {
        return;
    }
    let entry = lua_bind::FighterManager::get_fighter_entry(manager, FighterEntryID(boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID)));
    if entry != 0 {
        update_ko_hud(entry as u64 + 0x41e4, gauge);
    }
}

unsafe fn perma_ko(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_ko") {
        return;
    }
    if boma.get_float(*FIGHTER_LITTLEMAC_INSTANCE_WORK_ID_FLOAT_KO_GAGE) < 100.0 {
        boma.set_float(100.0, *FIGHTER_LITTLEMAC_INSTANCE_WORK_ID_FLOAT_KO_GAGE);
        set_ko_hud(boma, 100);
        boma.on_flag(*FIGHTER_LITTLEMAC_INSTANCE_WORK_ID_FLAG_REQUEST_KO_GAUGE_MAX_EFFECT);
    }
    boma.set_int(600, *FIGHTER_LITTLEMAC_INSTANCE_WORK_ID_INT_KO_GAGE_MAX_KEEP_FRAME);
}

unsafe extern "C" fn littlemac_frame(fighter: &mut L2CFighterCommon) {
    perma_ko(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, littlemac_frame);
}
