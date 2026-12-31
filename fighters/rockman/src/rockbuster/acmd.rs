use super::*;

unsafe extern "C" fn game_regular_bomb(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 45, 76, 0, 44, 3.8, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
}

unsafe extern "C" fn game_explode_bomb(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 45, 76, 0, 44, 12.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_fuse_bomb(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_spark_s"), Hash40::new("top"), 0, 5.4, 0, 0, 0, 0, 0.3, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_explode_bomb(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_explode_bomb(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_s03"));
    }
}

unsafe extern "C" fn game_regular_blade(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.33, 40, 49, 0, 37, 2.85, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 16, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_regular_blade(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("rockman_metalblade"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.14, true);
    }
}

unsafe extern "C" fn game_regular_ice(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 65, 172, 0, 5, 1.2, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_regular_ice(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_hit_ice_s"), Hash40::new("top"), 0, 0, -2, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn game_explode_ice(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_explode_ice(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_freezer"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
}

pub fn install_bomb(agent: &mut Agent) {
    agent.acmd("game_haved", acmd_stub, Priority::Low);
    agent.acmd("effect_haved", effect_fuse_bomb, Priority::Low);
    agent.acmd("sound_haved", acmd_stub, Priority::Low);
    agent.acmd("game_regular", game_regular_bomb, Priority::Low);
    agent.acmd("effect_regular", effect_fuse_bomb, Priority::Low);
    agent.acmd("sound_regular", acmd_stub, Priority::Low);
    agent.acmd("game_explode", game_explode_bomb, Priority::Low);
    agent.acmd("effect_explode", effect_explode_bomb, Priority::Low);
    agent.acmd("sound_explode", sound_explode_bomb, Priority::Low);
}

pub fn install_blade(agent: &mut Agent) {
    agent.acmd("game_haved", acmd_stub, Priority::Low);
    agent.acmd("effect_haved", acmd_stub, Priority::Low);
    agent.acmd("sound_haved", acmd_stub, Priority::Low);
    agent.acmd("game_regular", game_regular_blade, Priority::Low);
    agent.acmd("effect_regular", effect_regular_blade, Priority::Low);
    agent.acmd("sound_regular", acmd_stub, Priority::Low);
}

pub fn install_ice(agent: &mut Agent) {
    agent.acmd("game_regular", game_regular_ice, Priority::Low);
    agent.acmd("effect_regular", effect_regular_ice, Priority::Low);
    agent.acmd("sound_regular", acmd_stub, Priority::Low);
    agent.acmd("game_explode", game_explode_ice, Priority::Low);
    agent.acmd("effect_explode", effect_explode_ice, Priority::Low);
    agent.acmd("sound_explode", acmd_stub, Priority::Low);
}
