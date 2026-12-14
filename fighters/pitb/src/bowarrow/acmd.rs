// Dark Pit's arrow: scripts for the custom bows. The damage comes from param_bowarrow.

use super::*;
use config::Special;

// Piercing Bow: the hitbox grows, sized for the doubled arrow.
unsafe extern "C" fn game_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 45, 80, 0, 40, 3.2, 0.0, 0.0, -3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2.2, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_PALUTENA);
        AttackModule::enable_safe_pos(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 3.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 4.4);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 5.6);
    }
}

// Guiding Bow: hitbox.
unsafe extern "C" fn game_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 361, 88, 0, 13, 1.3, 0.0, 0.0, -1.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2.2, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_PALUTENA);
        AttackModule::enable_safe_pos(boma);
    }
}

// Piercing Bow: the arrow, twice as big, glints trailing it.
unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pitb_pa_fly_arrow"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 2, true);
        EFFECT_FOLLOW(agent, Hash40::new("pitb_pa_fly_arrow2"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 2, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("pitb_pa_stick_arrow"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 1, 1, 1, 0, 0, 360, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

// Guiding Bow: the arrow, glints left along its curve.
unsafe extern "C" fn effect_fly_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pitb_pa_fly_arrow"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("pitb_pa_fly_arrow2"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("pitb_pa_stick_arrow"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.4, 1, 1, 1, 0, 0, 360, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_fly", 2 => game_fly_c2, 3 => game_fly_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_fly", 2 => effect_fly_c2, 3 => effect_fly_c3);
}
