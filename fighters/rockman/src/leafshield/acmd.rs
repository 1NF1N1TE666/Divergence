use super::*;

unsafe extern "C" fn game_shield_plant(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("leafshield1"), 2.25, 45, 42, 0, 49, 3.1, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 20, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("leafshield2"), 2.25, 45, 42, 0, 49, 3.1, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 20, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 0, Hash40::new("leafshield3"), 2.25, 45, 42, 0, 49, 3.1, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 20, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 3, 0, Hash40::new("leafshield4"), 2.25, 45, 42, 0, 49, 3.1, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 20, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_fly_skull(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("leafshield1"), 2.0, 65, 50, 0, 40, 1.8, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 11, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_aura"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("leafshield2"), 2.0, 65, 50, 0, 40, 1.8, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 11, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_aura"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 0, Hash40::new("leafshield3"), 2.0, 65, 50, 0, 40, 1.8, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 11, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_aura"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 3, 0, Hash40::new("leafshield4"), 2.0, 65, 50, 0, 40, 1.8, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 11, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_aura"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_fly_plant(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("leafshield1"), 4.2, 45, 35, 0, 20, 2.2, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 32, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("leafshield2"), 4.2, 45, 35, 0, 20, 2.2, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 32, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 0, Hash40::new("leafshield3"), 4.2, 45, 35, 0, 20, 2.2, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 32, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 3, 0, Hash40::new("leafshield4"), 4.2, 45, 35, 0, 20, 2.2, -1.0, -0.5, 0.0, Some(1.0), Some(0.5), Some(0.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 32, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn effect_start_skull(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf01"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf02"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf03"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf04"), *MESH_VISIBILITY_TRUE, false);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield1"), 0, 0, 0, 0, 0, 0, 0.8, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield2"), 0, 0, 0, 0, 0, 0, 0.8, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield3"), 0, 0, 0, 0, 0, 0, 0.8, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield4"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
}

unsafe extern "C" fn effect_start_plant(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf01"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf02"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf03"), *MESH_VISIBILITY_TRUE, false);
        VisibilityModule::set_mesh_visibility(boma, Hash40::new("leaf04"), *MESH_VISIBILITY_TRUE, false);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_start_pink"), Hash40::new("leafshield1"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_start_pink"), Hash40::new("leafshield2"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_start_pink"), Hash40::new("leafshield3"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_start_pink"), Hash40::new("leafshield4"), 0, 0, 0, 0, -0.00001, 0, 1, true);
    }
}

unsafe extern "C" fn effect_shield_skull(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield1"), 0, 0, 0, 0, 0, 0, 0.7, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield2"), 0, 0, 0, 0, 0, 0, 0.7, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield3"), 0, 0, 0, 0, 0, 0, 0.7, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield4"), 0, 0, 0, 0, 0, 0, 0.7, true);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_fly_skull(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield1"), 0, 0, 0, 0, 0, 0, 0.9, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield2"), 0, 0, 0, 0, 0, 0, 0.9, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield3"), 0, 0, 0, 0, 0, 0, 0.9, true);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_skull_flame"), Hash40::new("leafshield4"), 0, 0, 0, 0, 0, 0, 0.9, true);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_shield_plant(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield1"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield2"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield3"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield4"), 0, 0, 0, 0, -0.00001, 0, 1, true);
    }
}

unsafe extern "C" fn effect_fly_plant(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_fly_pink"), Hash40::new("top"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield1"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield2"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield3"), 0, 0, 0, 0, -0.00001, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_leaf_pink"), Hash40::new("leafshield4"), 0, 0, 0, 0, -0.00001, 0, 1, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("rockman_skullbarrier");
    agent.acmd("game_shield", acmd_stub, Priority::Low);
    agent.acmd("effect_shield", effect_shield_skull, Priority::Low);
    agent.acmd("game_fly", game_fly_skull, Priority::Low);
    agent.acmd("effect_fly", effect_fly_skull, Priority::Low);
    agent.acmd("game_start", acmd_stub, Priority::Low);
    agent.acmd("effect_start", effect_start_skull, Priority::Low);
    agent.acmd("game_shieldreverse", acmd_stub, Priority::Low);
    agent.acmd("effect_shieldreverse", effect_shield_skull, Priority::Low);
    agent.acmd("game_flyreverse", game_fly_skull, Priority::Low);
    agent.acmd("effect_flyreverse", effect_fly_skull, Priority::Low);
    agent.acmd("game_startreverse", acmd_stub, Priority::Low);
    agent.acmd("effect_startreverse", effect_start_skull, Priority::Low);
    agent.install();

    let agent = &mut config::agent("rockman_plantbarrier");
    agent.acmd("game_shield", game_shield_plant, Priority::Low);
    agent.acmd("effect_shield", effect_shield_plant, Priority::Low);
    agent.acmd("game_fly", game_fly_plant, Priority::Low);
    agent.acmd("effect_fly", effect_fly_plant, Priority::Low);
    agent.acmd("game_start", game_shield_plant, Priority::Low);
    agent.acmd("effect_start", effect_start_plant, Priority::Low);
    agent.acmd("game_shieldreverse", game_shield_plant, Priority::Low);
    agent.acmd("effect_shieldreverse", effect_shield_plant, Priority::Low);
    agent.acmd("game_flyreverse", game_fly_plant, Priority::Low);
    agent.acmd("effect_flyreverse", effect_fly_plant, Priority::Low);
    agent.acmd("game_startreverse", game_shield_plant, Priority::Low);
    agent.acmd("effect_startreverse", effect_start_plant, Priority::Low);
    agent.install();
}
