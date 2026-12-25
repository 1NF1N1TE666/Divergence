// Bayonetta's statuses. her smash charges have their own pre scripts, which skip the common ones
// general_statuses/attackx4.rs hooks, so they are blocked here
use super::*;
use globals::*;

// claude code: no smash attack charging (Smash 64), as for the rest of the cast
unsafe extern "C" fn attack_s4_hold_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_ATTACK_S4);
    1.into()
}

// claude code: the same for up smash
unsafe extern "C" fn attack_hi4_hold_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_ATTACK_HI4);
    1.into()
}

// claude code: the same for down smash
unsafe extern "C" fn attack_lw4_hold_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_ATTACK_LW4);
    1.into()
}

// claude code: the same for a held item's smash swing
unsafe extern "C" fn item_swing_s4_hold_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_ITEM_SWING_S4);
    1.into()
}

pub fn install(agent: &mut Agent) {
    agent.status(Pre, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, attack_s4_hold_pre);
    agent.status(Pre, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, attack_hi4_hold_pre);
    agent.status(Pre, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, attack_lw4_hold_pre);
    agent.status(Pre, *FIGHTER_STATUS_KIND_ITEM_SWING_S4_HOLD, item_swing_s4_hold_pre);
}
