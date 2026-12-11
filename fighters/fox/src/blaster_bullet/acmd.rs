// Fox's blaster shot: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// Impact Blaster: hitbox that weakens with distance.
unsafe extern "C" fn game_fly_impact(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.3, 361, 100, 8, 0, 1.1, 0.0, 0.0, 0.8, Some(0.0), Some(0.0), Some(4.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_blaster_throw_down"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 4.0);
    }
    wait(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 3.0);
    }
    wait(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 2.0);
    }
}

// Charge Blaster: one strong hitbox.
unsafe extern "C" fn game_fly_charge(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.5, 60, 92, 0, 40, 4.5, 0.0, 0.0, 0.8, Some(0.0), Some(0.0), Some(1.2), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
}

// Charge Blaster: ball of energy in place of the laser.
unsafe extern "C" fn effect_fly_charge(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_charge_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("fox_blaster_bullet"), true, true);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_fly", 2 => game_fly_impact, 3 => game_fly_charge);
    config::custom_acmd!(agent, Special::Neutral, "effect_fly", 3 => effect_fly_charge, _ => acmd_stub);
}
