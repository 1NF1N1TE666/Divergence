use super::*;
use globals::*;

const THUNDER_MAX: u64 = 0x20682d7c6b;
const ARCFIRE_MAX: u64 = 0x2203952c8f;
const ELWIND_MAX: u64 = 0x223d7cc6af;
const NOSFERATU_MAX: u64 = 0x1f3fcc7e7d;
const LEVIN_MAX: u64 = 0x1d517ad274;

unsafe fn perma_uses(boma: *mut BattleObjectModuleAccessor) {
    let all = config::has_live_edit(boma, "perma_all");
    let tomes = all || config::has_live_edit(boma, "perma_tomes");
    let max = |field| WorkModule::get_param_int(boma, hash40("param_private"), field);
    if tomes || config::has_live_edit(boma, "perma_thunder") {
        WorkModule::set_int(boma, max(THUNDER_MAX), *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_N_CURRENT_POINT);
    }
    if tomes || config::has_live_edit(boma, "perma_arcfire") {
        WorkModule::set_float(boma, max(ARCFIRE_MAX) as f32, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLOAT_SPECIAL_S_CURRENT_POINT);
    }
    if tomes || config::has_live_edit(boma, "perma_elwind") {
        WorkModule::set_int(boma, max(ELWIND_MAX), *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_HI_CURRENT_POINT);
    }
    if tomes || config::has_live_edit(boma, "perma_nosferatu") {
        WorkModule::set_int(boma, max(NOSFERATU_MAX), *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_LW_CURRENT_POINT);
    }
    if all || config::has_live_edit(boma, "perma_levin") {
        WorkModule::set_int(boma, max(LEVIN_MAX), *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_THUNDER_SWORD_CURRENT_POINT);
    }
}

unsafe extern "C" fn reflet_frame(fighter: &mut L2CFighterCommon) {
    perma_uses(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, reflet_frame);
}
