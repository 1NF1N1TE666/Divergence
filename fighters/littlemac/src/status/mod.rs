use super::*;
use globals::*;

pub fn install(agent: &mut Agent) {}

// claude code: Raging Straight Lunge can't turn: both turn dashes become the plain ones before they start.
unsafe extern "C" fn raging_dash_turn_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::set_status_kind_interrupt(fighter.module_accessor, *FIGHTER_LITTLEMAC_STATUS_KIND_SPECIAL_N_DASH);
    1.into()
}

// the max dash version of raging_dash_turn_pre
unsafe extern "C" fn raging_max_dash_turn_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::set_status_kind_interrupt(fighter.module_accessor, *FIGHTER_LITTLEMAC_STATUS_KIND_SPECIAL_N_MAX_DASH);
    1.into()
}

// installs the Raging Straight Lunge status changes (for Custom::statuses)
pub unsafe fn raging(fighter: &mut L2CFighterCommon) {
    config::custom_status(fighter, Special::Neutral, *FIGHTER_LITTLEMAC_STATUS_KIND_SPECIAL_N_DASH_TURN, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, raging_dash_turn_pre as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_LITTLEMAC_STATUS_KIND_SPECIAL_N_MAX_DASH_TURN, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, raging_max_dash_turn_pre as *const ());
}
