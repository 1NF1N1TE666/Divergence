// Villager's sapling: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// the sapling's tripping hitbox
unsafe fn trip_box(agent: &mut L2CAgentBase) {
    ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 361, 0, 0, 30, 2.1, 0.0, 2.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 1.0, 75, false, false, false, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
}

// Appear, custom 2: hitboxes and timing.
unsafe extern "C" fn game_appear_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 45.0);
    if is_excute(agent) {
        trip_box(agent);
    }
}

// Tripping, custom 2: hitboxes and timing.
unsafe extern "C" fn game_trip_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        trip_box(agent);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_appear", 2 => game_appear_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_wait", 2 => game_trip_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_grow", 2 => game_trip_c2, _ => acmd_stub);
}
