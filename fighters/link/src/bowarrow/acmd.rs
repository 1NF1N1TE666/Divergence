use super::*;

unsafe extern "C" fn game_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WN_LINK_BOWARROW_INSTANCE_WORK_ID_INT_SHOOT_NUM) <= 0 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 45, 101, 0, 31, 1.5, 0.0, 0.0, 0.0, None, None, None, 1.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 45, 152, 0, 68, 1.5, 0.0, 0.0, 0.0, None, None, None, 1.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    }
}

unsafe extern "C" fn game_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WN_LINK_BOWARROW_INSTANCE_WORK_ID_INT_SHOOT_NUM) <= 0 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 361, 43, 0, 10, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 361, 66, 0, 23, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    }
}

unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow_trace"), Hash40::new("arrow"), 0, 0, 1, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow"), Hash40::new("arrow"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("link_arrow_blaze"), Hash40::new("arrow"), 0, 0, 0, 0, 0, 0, 0.6, true);
        }
        wait(lua_state, 6.0);
    }
}

unsafe extern "C" fn effect_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow_trace"), Hash40::new("arrow"), 0, 0, 1, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow"), Hash40::new("arrow"), 0, 0, 0, 0, 0, 0, 1, true);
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
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_blaze"), false, false);
        EFFECT(agent, Hash40::new("link_arrow_blaze"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2.5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 78.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_stick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2.5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_blaze"), false, false);
        EFFECT(agent, Hash40::new("link_arrow_blaze"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 78.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_fly_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WN_LINK_BOWARROW_INSTANCE_WORK_ID_INT_SHOOT_NUM) <= 0 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 1.25, 361, 11, 0, 6, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 1.25, 361, 10, 0, 14, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    }
}

unsafe extern "C" fn game_fly_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WN_LINK_BOWARROW_INSTANCE_WORK_ID_INT_SHOOT_NUM) <= 0 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 3.1, 361, 18, 0, 13, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 3.1, 361, 21, 0, 28, 1.35, 0.0, 0.0, 0.0, None, None, None, 0.4, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
            AttackModule::enable_safe_pos(boma);
        }
    }
}

unsafe extern "C" fn game_stick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 75, 50, 0, 65, 5.0, 0.0, 3.5, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_fly_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow_trace"), Hash40::new("arrow"), 0, 0, 1, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow"), Hash40::new("arrow"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, true);
        }
        wait(lua_state, 8.0);
    }
}

unsafe extern "C" fn effect_fly_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow_trace"), Hash40::new("arrow"), 0, 0, 1, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("link_arrow"), Hash40::new("arrow"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 1.5, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_stick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2.5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("sys_damage_fire"), false, false);
        EFFECT(agent, Hash40::new("link_bomb"), Hash40::new("top"), 0, 2, -4, 0, 0, 0, 0.45, 0, 0, 0, 0, 0, 0, true);
    }
    for _ in 0..7 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 1, -4, 0, 0, 0, 0.9, 3, 0, 3, 0, 0, 0, true);
        }
        wait(lua_state, 12.0);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, -5, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 9.0);
    }
}

unsafe extern "C" fn effect_stick_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2.5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("sys_damage_fire"), false, false);
    }
    frame(lua_state, 78.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_hitstick_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow_trace"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("link_arrow"), true, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_stick_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_link_special_n05"));
        PLAY_SE(agent, Hash40::new("se_common_fire_ll"));
    }
}

pub fn install() {
    let agent = &mut config::agent("link_bowarrow_c2");
    agent.acmd("game_fly", game_fly_c2, Priority::High);
    agent.acmd("effect_fly", effect_fly_c2, Priority::High);
    agent.acmd("effect_stick", effect_stick_c2, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("link_bowarrow_c3");
    agent.acmd("game_fly", game_fly_c3, Priority::High);
    agent.acmd("effect_fly", effect_fly_c3, Priority::High);
    agent.acmd("effect_stick", effect_stick_c3, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c3, Priority::High);
    agent.install();

    let agent = &mut config::agent("link_bowarrow_c4");
    agent.acmd("game_fly", game_fly_c4, Priority::High);
    agent.acmd("game_stick", game_stick_c4, Priority::High);
    agent.acmd("effect_fly", effect_fly_c4, Priority::High);
    agent.acmd("effect_stick", effect_stick_c4, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c4, Priority::High);
    agent.acmd("sound_stick", sound_stick_c4, Priority::High);
    agent.install();

    let agent = &mut config::agent("link_bowarrow_c5");
    agent.acmd("game_fly", game_fly_c5, Priority::High);
    agent.acmd("effect_fly", effect_fly_c5, Priority::High);
    agent.acmd("effect_stick", effect_stick_c5, Priority::High);
    agent.acmd("effect_hitstick", effect_hitstick_c5, Priority::High);
    agent.install();
}
