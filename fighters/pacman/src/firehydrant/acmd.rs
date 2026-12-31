use super::*;

unsafe extern "C" fn game_fall_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 60, 80, 0, 60, 5.0, 0.0, 6.0, 0.0, Some(0.0), Some(2.0), Some(0.0), 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, -1.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
}

unsafe extern "C" fn game_down_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("rot2"), 6.0, 45, 90, 0, 30, 5.0, 0.0, -1.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -1.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_fly_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("rot2"), 15.0, 45, 90, 0, 30, 5.0, 0.0, -1.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -3.8, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("pacman_fireplug_fly"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pacman_fireplug_smoke"), Hash40::new("rot"), 0, -4, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("rot"), 0, 0, 4.5, 0, 0, 0, 0.8, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("rot"), 0, 0, -4.5, 0, 180, 0, 0.8, true);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_fall_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 361, 0, 0, 0, 6.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 50, 88, 0, 50, 14.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1, 0.02, 1000, 1, 0, 6, 30, 60);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_explosion"), 0, false, 0x50000000);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe extern "C" fn game_wait_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 50, 88, 0, 50, 14.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1, 0.02, 1000, 1, 0, 6, 30, 60);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_explosion"), 0, false, 0x50000000);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe extern "C" fn effect_fall_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    wait(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 6, 0, 0, 0, 90, 1.9, 0, 0, 0, 0, 0, 0, false);
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
    }
}

unsafe extern "C" fn effect_wait_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 6, 0, 0, 0, 90, 1.9, 0, 0, 0, 0, 0, 0, false);
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
    }
}

unsafe extern "C" fn sound_fall_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    wait(lua_state, 20.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_common_bomb_l"));
    }
}

unsafe extern "C" fn sound_wait_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_common_bomb_l"));
    }
}

pub fn install_c2(agent: &mut Agent) {
    agent.acmd("game_fall", game_fall_c2, Priority::High);
    agent.acmd("game_down", game_down_c2, Priority::High);
    agent.acmd("game_fly", game_fly_c2, Priority::High);
    agent.acmd("effect_fly", effect_fly_c2, Priority::High);
}

pub fn install_c3(agent: &mut Agent) {
    agent.acmd("game_fall", game_fall_c3, Priority::High);
    agent.acmd("game_wait", game_wait_c3, Priority::High);
    agent.acmd("effect_fall", effect_fall_c3, Priority::High);
    agent.acmd("effect_wait", effect_wait_c3, Priority::High);
    agent.acmd("sound_fall", sound_fall_c3, Priority::High);
    agent.acmd("sound_wait", sound_wait_c3, Priority::High);
}
