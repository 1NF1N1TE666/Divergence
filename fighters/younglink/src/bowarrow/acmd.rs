use super::*;

unsafe extern "C" fn game_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.25);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.25, 78, 0, 0, 18, 1.2, 0.0, 0.0, 0.0, None, None, None, 0.25, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, -0.6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.25);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.1, 78, 0, 0, 38, 1.2, 0.0, 0.0, 0.0, None, None, None, 0.25, 0.65, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, -1.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_fly_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.25);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 45, 79, 0, 108, 1.33, 0.0, 0.0, 0.0, None, None, None, 1.1, 1.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, -2.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_fly_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.25);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 78, 37, 0, 38, 1.2, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, -2.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_stick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 75, 50, 0, 65, 5.0, 0.0, 3.5, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_trace"), Hash40::new("top"), 0, 0, -11, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow"), Hash40::new("top"), 0, -0.5, -1, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.45, true);
        }
        wait(lua_state, 8.0);
    }
}

unsafe extern "C" fn effect_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_trace"), Hash40::new("top"), 0, 0, -11, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow"), Hash40::new("top"), 0, -0.5, -1, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 1.5, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_fly_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_trace"), Hash40::new("top"), 0, 0, -11, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow"), Hash40::new("top"), 0, -0.5, -1, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_blaze"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 0.5, true);
        }
        wait(lua_state, 6.0);
    }
}

unsafe extern "C" fn effect_fly_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_trace"), Hash40::new("top"), 0, 0, -11, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow"), Hash40::new("top"), 0, -0.5, -1, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 3, 6, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_stick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("sys_damage_fire"), false, false);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 2, -4, 0, 0, 0, 0.45, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("younglink_arrow_fire"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 1.6, false);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 1, -4, 0, 0, 0, 0.9, 3, 0, 3, 0, 0, 0, true);
        }
        wait(lua_state, 12.0);
    }
    frame(lua_state, 42.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_stick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_stick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_blaze"), false, false);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("younglink_arrow_blaze"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_stick_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_blaze"), false, false);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("younglink_arrow_blaze"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("younglink_arrow"), true, true);
        EFFECT(agent, Hash40::new("younglink_arrow_hit"), Hash40::new("top"), 0, -0.3, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_stick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_younglink_special_n05"));
        PLAY_SE(agent, Hash40::new("se_common_fire_ll"));
    }
}

pub fn install_c2(agent: &mut Agent) {
    agent.acmd("game_fly", game_fly_c2, Priority::High);
    agent.acmd("game_stick", game_stick_c2, Priority::High);
    agent.acmd("effect_fly", effect_fly_c2, Priority::High);
    agent.acmd("effect_stick", effect_stick_c2, Priority::High);
    agent.acmd("sound_stick", sound_stick_c2, Priority::High);
}

pub fn install_c3(agent: &mut Agent) {
    agent.acmd("game_fly", game_fly_c3, Priority::High);
    agent.acmd("effect_fly", effect_fly_c3, Priority::High);
    agent.acmd("effect_stick", effect_stick_c3, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c3, Priority::High);
}

pub fn install_c4(agent: &mut Agent) {
    agent.acmd("game_fly", game_fly_c4, Priority::High);
    agent.acmd("effect_fly", effect_fly_c4, Priority::High);
    agent.acmd("effect_stick", effect_stick_c4, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c4, Priority::High);
}

pub fn install_c5(agent: &mut Agent) {
    agent.acmd("game_fly", game_fly_c5, Priority::High);
    agent.acmd("effect_fly", effect_fly_c5, Priority::High);
    agent.acmd("effect_stick", effect_stick_c5, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c5, Priority::High);
}
