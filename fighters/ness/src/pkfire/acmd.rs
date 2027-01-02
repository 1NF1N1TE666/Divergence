use super::*;

unsafe extern "C" fn game_shoot_weak(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 80, 90, 0, 29, 3.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_PSI);
        AttackModule::enable_safe_pos(boma);
        AttackModule::set_no_finish_camera(boma, 0, true, false);
    }
}

unsafe extern "C" fn game_pillar_bonfire(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.5, 90, 125, 0, 27, 6.6, 0.0, 3.1, 2.0, None, None, None, 0.0, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 10, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 80, 30, 0, 10, 4.7, 0.0, 9.6, 2.0, None, None, None, 0.0, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 10, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1.0, 0.05, 200.0, 0.8, 0.0, 13.0, 26.0, 60);
        sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
    }
}

unsafe extern "C" fn game_pillarair_bonfire(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.5, 80, 190, 0, 43, 6.6, 0.0, 3.1, 2.0, None, None, None, 0.33, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 10, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 70, 45, 0, 16, 4.7, 0.0, 9.6, 2.0, None, None, None, 0.33, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 10, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1.0, 0.05, 200.0, 0.8, 0.0, 13.0, 26.0, 60);
        sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
    }
}

unsafe extern "C" fn game_pillar_burst(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 45, 100, 0, 40, 8.0, 0.0, 3.1, 1.5, None, None, None, 1.0, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 11, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
    }
}

unsafe extern "C" fn effect_shoot_bonfire(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ness_pkfi_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 3, 3, 5, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_shoot_burst(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ness_pkfi_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, -2, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.75, 1.0);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_pillar_bonfire(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("ness_pkfi_bomb"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_pillar_burst(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ness_pkfi_bomb"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
    }
}

pub fn install() {
    let agent = &mut config::agent("ness_pkfire_bonfire");
    agent.acmd("game_shoot", game_shoot_weak, Priority::High);
    agent.acmd("game_shootair", game_shoot_weak, Priority::High);
    agent.acmd("game_pillar", game_pillar_bonfire, Priority::High);
    agent.acmd("game_pillarair", game_pillarair_bonfire, Priority::High);
    agent.acmd("effect_shoot", effect_shoot_bonfire, Priority::High);
    agent.acmd("effect_shootair", effect_shoot_bonfire, Priority::High);
    agent.acmd("effect_pillar", effect_pillar_bonfire, Priority::High);
    agent.acmd("effect_pillarair", effect_pillar_bonfire, Priority::High);
    agent.install();

    let agent = &mut config::agent("ness_pkfire_burst");
    agent.acmd("game_shoot", game_shoot_weak, Priority::High);
    agent.acmd("game_shootair", game_shoot_weak, Priority::High);
    agent.acmd("game_pillar", game_pillar_burst, Priority::High);
    agent.acmd("game_pillarair", game_pillar_burst, Priority::High);
    agent.acmd("effect_shoot", effect_shoot_burst, Priority::High);
    agent.acmd("effect_shootair", effect_shoot_burst, Priority::High);
    agent.acmd("effect_pillar", effect_pillar_burst, Priority::High);
    agent.acmd("effect_pillarair", effect_pillar_burst, Priority::High);
    agent.install();
}
