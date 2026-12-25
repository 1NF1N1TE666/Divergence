use super::*;
use globals::*;

// the wall jump out of the up special is a tether's (common general_statuses/walljump.rs)
unsafe extern "C" fn special_hi_wall_jump_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let original = smashline::original_status(Main, fighter, *FIGHTER_MASTER_STATUS_KIND_SPECIAL_HI_WALL_JUMP);
    crate::fighters::common::general_statuses::walljump::tether_wall_jump(fighter, |fighter| original(fighter))
}

pub fn install(agent: &mut Agent) {
    agent.status(Main, *FIGHTER_MASTER_STATUS_KIND_SPECIAL_HI_WALL_JUMP, special_hi_wall_jump_main);
}