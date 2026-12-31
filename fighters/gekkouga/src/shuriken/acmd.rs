use super::*;

unsafe extern "C" fn game_shuriken_maxshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.5, 60, 70, 0, 10, 2.0, 0.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 1.0, 0.8, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.857, 57, 70, 0, 10, 2.0, 3.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 1.0, 0.6, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA_d, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 70.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 1, 1, Hash40::new("top"), 3.0, 45, 100, 0, 70, 4.0, 3.0, 0.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_shuriken_maxshot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 110, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.286, 107, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 120, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.286, 117, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 130, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.286, 127, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 135, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.286, 132, 70, 0, 60, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn sound_shuriken_maxshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_n04"));
    }
    wait(lua_state, 49.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_n04"));
    }
}

unsafe extern "C" fn sound_shuriken_maxshot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_gekkouga_special_n04"));
    }
    wait(lua_state, 30.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_gekkouga_attack_water"));
    }
}

unsafe extern "C" fn game_shuriken_shot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 50, 37, 0, 10, 2.0, 0.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 1.0, 0.8, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 1.2, 50, 70, 0, 10, 2.0, 3.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 1.0, 0.8, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -6, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_shuriken_shot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 93, 24, 0, 90, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 93, 45, 0, 90, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 1, 1, Hash40::new("top"), 3.0, 98, 45, 0, 90, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn sound_shuriken_shot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_n02"));
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_n02"));
    }
    wait(lua_state, 3.0);
}

unsafe extern "C" fn sound_shuriken_shot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_gekkouga_special_n02"));
    }
}

unsafe extern "C" fn effect_shuriken_shot_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_tail_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, -3, 0, 180, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.7);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_shuriken_maxshot_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_tail"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, -3, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.7);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn game_shuriken_shot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.5, 50, 32, 0, 7, 5.0, 0.0, 0.0, 0.0, None, None, None, 0.33, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -0.75, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 5.5, 50, 72, 0, 17, 5.0, 0.0, 0.0, 0.0, None, None, None, 0.33, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2.75, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        attack!(agent, *MA_MSC_CMD_ATTACK_SET_LERP, 0, 1);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_shuriken_maxshot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 50, 55, 0, 20, 2.0, 0.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 0.33, 0.6, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 0.5, 18, 100, 25, 0, 3.0, 3.0, 0.0, 0.0, Some(-2.0), Some(0.0), Some(0.0), 0.15, 0.6, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, true, 0, 0.0, 4, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA_d, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        attack!(agent, *MA_MSC_CMD_ATTACK_SET_LERP, 0, 1);
    }
}

unsafe extern "C" fn game_shuriken_maxvanish_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.5, 60, 96, 0, 32, 6.5, 3.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -2.25, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_shuriken_shot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for (length, size) in [(10.0, 1.0), (3.0, 2.1), (2.0, 3.4), (2.0, 6.0), (2.0, 8.0)] {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 0.6, 40, 100, 0, 10, size, 0.0, 0.0, 0.0, None, None, None, 0.33, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 6, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
            ATTACK(agent, 1, 0, Hash40::new("top"), 2.2, 40, 100, 0, 10, size, 0.0, 0.0, 0.0, None, None, None, 0.33, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 6, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
            attack!(agent, *MA_MSC_CMD_ATTACK_SET_LERP, 0, 1);
        }
        wait(lua_state, length);
    }
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.75, 361, 120, 0, 20, 13.0, 0.0, 0.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.75, 361, 120, 0, 20, 13.0, 0.0, 0.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        attack!(agent, *MA_MSC_CMD_ATTACK_SET_LERP, 0, 1);
    }
    wait(lua_state, 15.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_shuriken_maxshot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for (length, size) in [(10.0, 1.0), (3.0, 2.1), (2.0, 3.4), (2.0, 6.0), (2.0, 8.0)] {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.2, 40, 100, 0, 10, size, 0.0, 0.0, 0.0, None, None, None, 0.33, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 6, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        }
        wait(lua_state, length);
    }
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.75, 361, 120, 0, 20, 13.0, 0.0, 0.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 15.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// the Electromagnetic Net ball: grows, bursts on frame 19, fizzles on 31
unsafe fn effect_net(agent: &mut L2CAgentBase, tail: &str, balls: [f32; 3]) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new(tail), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("gekkouga_water_impact_air"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_ball"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, balls[0], true);
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_crackle"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    let mut at = 0.0;
    for f in [2.0, 4.0, 6.0, 8.0, 10.0, 11.0, 12.0, 13.0, 14.0, 16.0, 18.0] {
        wait(lua_state, f - at);
        at = f;
        if is_excute(agent) {
            if f == 10.0 || f == 13.0 {
                EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_net_ball"), false, true);
            }
            if f == 11.0 || f == 14.0 {
                EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_ball"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, balls[if f == 11.0 { 1 } else { 2 }], true);
            }
            if f % 2.0 == 0.0 {
                EFFECT(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 1, 1, 1, 0, 0, 360, true);
                LAST_EFFECT_SET_ALPHA(agent, 0.7);
            }
        }
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_net_ball"), false, true);
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_net_crackle"), false, true);
        EFFECT(agent, Hash40::new("gekkouga_net_burst"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("gekkouga_water_impact_air"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 360, true);
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_crackle"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.2, true);
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_crackle"), Hash40::new("top"), 0, 6.0, 4.0, 0, 0, 90, 1.4, true);
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_crackle"), Hash40::new("top"), 0, -4.5, -4.0, 0, 0, -90, 1.4, true);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_net_crackle"), false, true);
        EFFECT(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 2, 2, 2, 0, 0, 360, true);
        EFFECT(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("top"), 0, 6.0, 4.0, 0, 0, 0, 1.2, 2, 2, 2, 0, 0, 360, true);
        EFFECT(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("top"), 0, -4.5, -4.0, 0, 0, 0, 1.2, 2, 2, 2, 0, 0, 360, true);
    }
}

unsafe extern "C" fn effect_shuriken_shot_c5(agent: &mut L2CAgentBase) {
    effect_net(agent, "gekkouga_mizusyuriken_tail_s", [1.0, 1.1, 1.5]);
}

unsafe extern "C" fn effect_shuriken_maxshot_c5(agent: &mut L2CAgentBase) {
    effect_net(agent, "gekkouga_mizusyuriken_tail", [1.2, 1.7, 2.3]);
}

unsafe extern "C" fn effect_shuriken_shot_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_tail_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("gekkouga_water_impact_air"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, -3, 0, 180, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_shuriken_maxshot_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_tail"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, true);
        EFFECT(agent, Hash40::new("gekkouga_water_impact_air"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, -3, 0, 180, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

pub fn install_c2(agent: &mut Agent) {
    agent.acmd("game_maxshot", game_shuriken_maxshot_c2, Priority::High);
    agent.acmd("sound_maxshot", sound_shuriken_maxshot_c2, Priority::High);
    agent.acmd("game_shot", game_shuriken_shot_c2, Priority::High);
    agent.acmd("sound_shot", sound_shuriken_shot_c2, Priority::High);
}

pub fn install_c3(agent: &mut Agent) {
    agent.acmd("game_maxshot", game_shuriken_maxshot_c3, Priority::High);
    agent.acmd("sound_maxshot", sound_shuriken_maxshot_c3, Priority::High);
    agent.acmd("game_shot", game_shuriken_shot_c3, Priority::High);
    agent.acmd("sound_shot", sound_shuriken_shot_c3, Priority::High);
    agent.acmd("effect_shot", effect_shuriken_shot_c3, Priority::High);
    agent.acmd("effect_maxshot", effect_shuriken_maxshot_c3, Priority::High);
}

pub fn install_c4(agent: &mut Agent) {
    agent.acmd("game_maxshot", game_shuriken_maxshot_c4, Priority::High);
    agent.acmd("game_shot", game_shuriken_shot_c4, Priority::High);
    agent.acmd("effect_shot", effect_shuriken_shot_c4, Priority::High);
    agent.acmd("effect_maxshot", effect_shuriken_maxshot_c4, Priority::High);
    agent.acmd("game_maxvanish", game_shuriken_maxvanish_c4, Priority::High);
}

pub fn install_c5(agent: &mut Agent) {
    agent.acmd("game_maxshot", game_shuriken_maxshot_c5, Priority::High);
    agent.acmd("game_shot", game_shuriken_shot_c5, Priority::High);
    agent.acmd("effect_shot", effect_shuriken_shot_c5, Priority::High);
    agent.acmd("effect_maxshot", effect_shuriken_maxshot_c5, Priority::High);
    agent.acmd("game_maxvanish", acmd_stub, Priority::High);
}
