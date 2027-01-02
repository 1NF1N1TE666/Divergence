use super::*;

unsafe extern "C" fn game_shoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PostureModule::set_scale(boma, 0.6, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 33, 37, 0, 66, 3.8, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 1.0, 0.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 8, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_hop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PostureModule::set_scale(boma, 0.6, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 33, 36, 0, 63, 3.8, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 1.0, 0.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 8, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_shoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ModelModule::set_joint_scale(boma, Hash40::new("rot"), &Vector3f{x: 0.0, y: 0.0, z: 0.0});
        ModelModule::set_mesh_visibility(boma, Hash40::new("wpn_cannonball"), false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 20, 70, 0, 85, 9.5, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 20, 70, 0, 65, 6.5, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_hop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ModelModule::set_joint_scale(boma, Hash40::new("rot"), &Vector3f{x: 0.0, y: 0.0, z: 0.0});
        ModelModule::set_mesh_visibility(boma, Hash40::new("wpn_cannonball"), false);
    }
}

unsafe extern "C" fn effect_shoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("koopajr_wind"), Hash40::new("top"), 0, 0, 4, 0, 0, 0, 0.8, true);
        LAST_EFFECT_SET_RATE(agent, 1.1);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 0, 0, 90, 0, 0, 0.8, 0, 0, 0, 0, 0, 360, true);
            EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, -2, -2, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 0, 0, 90, 0, 0, 1, 0, 0, 0, 0, 0, 360, true);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_bound_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, -4, 0, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_bound_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
}

unsafe extern "C" fn sound_shoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_koopajr_special_n03"));
        PLAY_SE(agent, Hash40::new("se_common_swing_08"));
    }
}

pub fn install() {
    let agent = &mut config::agent("koopajr_cannonball_c2");
    agent.acmd("game_shoot", game_shoot_c2, Priority::High);
    agent.acmd("game_hop", game_hop_c2, Priority::High);
    agent.acmd("effect_bound", effect_bound_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("koopajr_cannonball_c3");
    agent.acmd("game_shoot", game_shoot_c3, Priority::High);
    agent.acmd("game_hop", game_hop_c3, Priority::High);
    agent.acmd("effect_shoot", effect_shoot_c3, Priority::High);
    agent.acmd("effect_bound", effect_bound_c3, Priority::High);
    agent.acmd("sound_hop", effect_bound_c3, Priority::High);
    agent.acmd("sound_shoot", sound_shoot_c3, Priority::High);
    agent.install();
}
