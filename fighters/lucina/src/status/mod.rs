use super::*;
use globals::*;

// Dancing Blade's second to fourth swings: Effortless Blade has no up or down swings

// custom 2 drops the up and down input before the swing picks its motion
unsafe fn effortless_swing(fighter: &mut L2CFighterCommon) {
    if config::custom_number(fighter.module_accessor, Special::Side) == 2 {
        fighter.off_flag(*FIGHTER_MARTH_STATUS_SPECIAL_S_FLAG_INPUT_HI);
        fighter.off_flag(*FIGHTER_MARTH_STATUS_SPECIAL_S_FLAG_INPUT_LW);
    }
}

// second swing
unsafe extern "C" fn special_s2_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    effortless_swing(fighter);
    smashline::original_status(Main, fighter, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S2)(fighter)
}

// third swing
unsafe extern "C" fn special_s3_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    effortless_swing(fighter);
    smashline::original_status(Main, fighter, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S3)(fighter)
}

// fourth swing
unsafe extern "C" fn special_s4_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    effortless_swing(fighter);
    smashline::original_status(Main, fighter, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S4)(fighter)
}

pub fn install(agent: &mut Agent) {
    agent.status(End, *FIGHTER_STATUS_KIND_SPECIAL_LW, fighters::common::general_statuses::exploding_end);
    agent.status(Main, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S2, special_s2_main);
    agent.status(Main, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S3, special_s3_main);
    agent.status(Main, *FIGHTER_MARTH_STATUS_KIND_SPECIAL_S4, special_s4_main);
}
