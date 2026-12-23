use super::*;
use globals::*;
use hooks::{fixed_uses, Uses};

const THUNDER_MAX: u64 = 0x20682d7c6b;
const ARCFIRE_MAX: u64 = 0x2203952c8f;
const ELWIND_MAX: u64 = 0x223d7cc6af;
const NOSFERATU_MAX: u64 = 0x1f3fcc7e7d;
const LEVIN_MAX: u64 = 0x1d517ad274;

unsafe fn hold_int(boma: *mut BattleObjectModuleAccessor, uses: Uses, max: u64, points: i32) -> bool {
    let amount = if uses == Uses::Full { WorkModule::get_param_int(boma, hash40("param_private"), max) } else { 0 };
    let is_off = WorkModule::get_int(boma, points) != amount;
    if is_off {
        WorkModule::set_int(boma, amount, points);
    }
    is_off
}

unsafe fn hold_float(boma: *mut BattleObjectModuleAccessor, uses: Uses, max: u64, points: i32) -> bool {
    let amount = if uses == Uses::Full { WorkModule::get_param_int(boma, hash40("param_private"), max) as f32 } else { 0.0 };
    let is_off = WorkModule::get_float(boma, points) != amount;
    if is_off {
        WorkModule::set_float(boma, amount, points);
    }
    is_off
}

unsafe fn hold_uses(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if !config::is_in_play(boma) {
        return;
    }
    let mut changed = false;
    if let Some(uses) = fixed_uses(boma, *FIGHTER_REFLET_MAGIC_KIND_THUNDER) {
        changed |= hold_int(boma, uses, THUNDER_MAX, *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_N_CURRENT_POINT);
    }
    if let Some(uses) = fixed_uses(boma, *FIGHTER_REFLET_MAGIC_KIND_GIGA_FIRE) {
        changed |= hold_float(boma, uses, ARCFIRE_MAX, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLOAT_SPECIAL_S_CURRENT_POINT);
    }
    if let Some(uses) = fixed_uses(boma, *FIGHTER_REFLET_MAGIC_KIND_EL_WIND) {
        changed |= hold_int(boma, uses, ELWIND_MAX, *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_HI_CURRENT_POINT);
    }
    if let Some(uses) = fixed_uses(boma, *FIGHTER_REFLET_MAGIC_KIND_RIZAIA) {
        changed |= hold_int(boma, uses, NOSFERATU_MAX, *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_SPECIAL_LW_CURRENT_POINT);
    }
    if let Some(uses) = fixed_uses(boma, *FIGHTER_REFLET_MAGIC_KIND_SWORD) {
        changed |= hold_int(boma, uses, LEVIN_MAX, *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_THUNDER_SWORD_CURRENT_POINT);
    }
    if changed {
        let shown = WorkModule::get_int(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_INT_HUD_MAGIC_KIND);
        FighterSpecializer_Reflet::change_hud_kind(&mut *(fighter.battle_object as *mut Fighter), shown);
    }
}

unsafe extern "C" fn reflet_frame(fighter: &mut L2CFighterCommon) {
    hold_uses(fighter);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, reflet_frame);
}
