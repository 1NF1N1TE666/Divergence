// Star Bit: ACMD scripts for the custom versions.

use super::*;

// Floaty Star Bit
unsafe extern "C" fn game_shoot_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        PostureModule::set_scale(boma, 2.3, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 53, 45, 0, 40, 1.7, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -1.5, 0.0, 38, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 38.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 2.143);
    }
    wait(lua_state, 38.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 1.286);
    }
}

unsafe extern "C" fn effect_shoot_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 94.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_break"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_burst_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_break"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
}

// Shooting Star Bit
unsafe extern "C" fn game_shoot_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.3, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.357, 60, 30, 0, 25, 2.0, 0.0, 0.0, 0.0, None, None, None, 0.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, -1.5, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 4.286);
    }
}

unsafe extern "C" fn effect_shoot_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("rosetta_strapiece_line"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, true);
    }
}

unsafe extern "C" fn effect_burst_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_break"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
    }
}

// runs the custom's game_shoot, or the game's
unsafe extern "C" fn game_shoot(agent: &mut L2CAgentBase) {
    match side_custom(agent.module_accessor) {
        2 => game_shoot_c2(agent),
        3 => game_shoot_c3(agent),
        _ => config::vanilla_acmd(agent, "game_shoot")
    }
}

// runs the custom's effect_shoot, or the game's
unsafe extern "C" fn effect_shoot(agent: &mut L2CAgentBase) {
    match side_custom(agent.module_accessor) {
        2 => effect_shoot_c2(agent),
        3 => effect_shoot_c3(agent),
        _ => config::vanilla_acmd(agent, "effect_shoot")
    }
}

// runs the custom's effect_burst, or the game's
unsafe extern "C" fn effect_burst(agent: &mut L2CAgentBase) {
    match side_custom(agent.module_accessor) {
        2 => effect_burst_c2(agent),
        3 => effect_burst_c3(agent),
        _ => config::vanilla_acmd(agent, "effect_burst")
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    agent.acmd("game_shoot", game_shoot, Priority::High);
    agent.acmd("effect_shoot", effect_shoot, Priority::High);
    agent.acmd("effect_burst", effect_burst, Priority::High);
}
