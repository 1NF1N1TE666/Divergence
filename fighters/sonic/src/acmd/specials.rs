use super::*;
use config::Special;

pub unsafe fn from_spin_charge(boma: *mut BattleObjectModuleAccessor) -> bool {
    let status = StatusModule::status_kind(boma);
    if [*FIGHTER_SONIC_STATUS_KIND_SPECIAL_LW_HOLD, *FIGHTER_STATUS_KIND_SPECIAL_LW].contains(&status)
    || (status == *FIGHTER_SONIC_STATUS_KIND_SPIN_JUMP && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_LW_HOLD) {
        return true;
    }
    let flag = if status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_DASH {
        *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_FLAG_SPECIAL_LW_HOLD
    } else if status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD {
        *FIGHTER_SONIC_STATUS_SPECIAL_S_HOLD_FLAG_SPECIAL_LW_HOLD
    } else if status == *FIGHTER_SONIC_STATUS_KIND_SPECIAL_S_HOLD_JUMP {
        *FIGHTER_SONIC_STATUS_SPECIAL_S_HOLD_JUMP_FLAG_SPECIAL_LW_HOLD
    } else if status == *FIGHTER_SONIC_STATUS_KIND_SPIN_JUMP {
        *FIGHTER_SONIC_STATUS_SPIN_JUMP_WORK_FLAG_SPECIAL_LW_HOLD
    } else {
        return false;
    };
    WorkModule::is_flag(boma, flag)
}

unsafe extern "C" fn effect_specialsdashhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) && !from_spin_charge(boma) {
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialsdashhi");
}

unsafe extern "C" fn effect_specialsdashlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) && !from_spin_charge(boma) {
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialsdashlw");
}

unsafe extern "C" fn effect_specialnhoming_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specialnhoming");
    for _ in 0..8 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, -90, 0, 0, 1.4, true);
            LAST_EFFECT_SET_COLOR(agent, 0.3, 0.6, 1.0);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialnhoming_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specialnhoming");
}

unsafe extern "C" fn game_specialairlwhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 180, 100, 5, 0, 20.0, 0.0, 5.0, 5.0, Some(0.0), Some(5.0), Some(15.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 5, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn effect_specialairlwhold_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spincharge_hold"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spinwind"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spinblur"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1.0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 1, 0, 0, 5, 0, 0, 0, true);
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.392, 0.588);
        }
        wait(lua_state, 17.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, -12, 0, 0, 0, 0.8, 5, 0, 15, 0, 0, 0, true);
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.392, 0.588);
        }
        wait(lua_state, 17.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.392, 0.588);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specialairlwhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spincharge_hold"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spinwind"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spinblur"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1.0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sonic_homing_hold"), Hash40::new("top"), 0, 5, 12, 0, -20, 0, 1.7, true);
            FOOT_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 1, 0, 0, 5, 0, 0, 0, true);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 0.392, 1.0, 0.588);
        }
        wait(lua_state, 16.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, -12, 0, 0, 0, 0.8, 5, 0, 15, 0, 0, 0, true);
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 0.392, 1.0, 0.588);
        }
        wait(lua_state, 17.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sonic_idling"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 0.392, 1.0, 0.588);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_specialairsendstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SONIC_GENERATE_ARTICLE_GIMMICKJUMP, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 100, 100, 0, 10.0, 0.0, -5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("head"), 1.0, 70, 40, 0, 100, 7.0, 0.0, 0.0, -2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("head"), 7.0, 60, 50, 0, 60, 7.0, 0.0, 0.0, -2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sonic_gimmck_impact"), Hash40::new("top"), 0, -0.5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_gimmckjump"), Hash40::new("top"), 0, 21, 0, 0, 0, 0, 0.8, true);
    }
}

unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sonic_gimmck_impact"), Hash40::new("top"), 0, -0.5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 18, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_gimmckjump"), Hash40::new("top"), 0, 15, 0, 0, 0, 0, 1.0, true);
    }
    frame(lua_state, 6.0);
    for _ in 0..6 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 0, 0, 90, 0, 0, 1.3, true);
            LAST_EFFECT_SET_COLOR(agent, 0.3, 0.6, 1.0);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn game_specialnhoming_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        MotionModule::set_rate(boma, 80.0);
    }
    if !WorkModule::is_flag(boma, *FIGHTER_SONIC_STATUS_SPECIAL_N_HOMING_FLAG_IS_KIRBY) {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("hip"), 7.0, 268, 65, 0, 24, 5.0, 0.5, 1.5, 0.0, Some(0.5), Some(1.5), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
            ATK_SET_SHIELD_SETOFF_MUL(agent, 0, 0.5);
            AttackModule::set_captured_same_time_attack(boma, 0, true);
        }
        } else {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("rot"), 7.0, 268, 65, 0, 24, 5.0, 0.5, 1.5, 0.0, Some(0.5), Some(1.5), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
                ATK_SET_SHIELD_SETOFF_MUL(agent, 0, 0.5);
                AttackModule::set_captured_same_time_attack(boma, 0, true);
                AttackModule::set_attack_keep_rumble(boma, 0, true);
            }
        }
}

unsafe extern "C" fn game_specialnhoming_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        MotionModule::set_rate(boma, 80.0);
    }
    if !WorkModule::is_flag(boma, *FIGHTER_SONIC_STATUS_SPECIAL_N_HOMING_FLAG_IS_KIRBY) {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("hip"), 7.0, 53, 72, 0, 67, 5.0, 0.5, 1.5, 0.0, Some(0.5), Some(1.5), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
            ATK_SET_SHIELD_SETOFF_MUL(agent, 0, 0.5);
            AttackModule::set_captured_same_time_attack(boma, 0, true);
        }
        } else {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("rot"), 7.0, 53, 72, 0, 67, 5.0, 0.5, 1.5, 0.0, Some(0.5), Some(1.5), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
                ATK_SET_SHIELD_SETOFF_MUL(agent, 0, 0.5);
                AttackModule::set_captured_same_time_attack(boma, 0, true);
                AttackModule::set_attack_keep_rumble(boma, 0, true);
            }
        }
}

unsafe extern "C" fn effect_specialnhomingstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sonic_spinwind"), Hash40::new("sphere"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnrebound_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialsdashattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsdashattack");
    }
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        AttackModule::clear_all(boma);
        ATTACK(agent, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT as u64, 0, Hash40::new("hip"), 12.0, 70, 70, 0, 80, 3.4, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT, true);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialsdashhop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsdashhop");
    }
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("hip"), 5.0, 70, 70, 0, 70, 3.0, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, 1, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 1, 1, Hash40::new("hip"), 5.0, 70, 70, 0, 70, 3.0, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, 1, true);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialsdashhop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsdashhop");
    }
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("hip"), 5.0, 70, 70, 0, 70, 3.0, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, 1, true);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialsspin_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsspin");
    }
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        UNABLE_AREA(agent, *FIGHTER_AREA_KIND_TREAD_JUMP_CHECK);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 3.0, 361, 112, 0, 66, 3.8, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SONIC_STATUS_SPIN_JUMP_WORK_ID_FLAG_ENABLE_JUMP_AERIAL);
        ENABLE_AREA(agent, *FIGHTER_AREA_KIND_TREAD_JUMP_CHECK);
    }
    frame(lua_state, 34.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 39.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_gimmickjump_appear_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_gimmickjump_fall_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 361, 60, 0, 10, 6.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_specialsdashhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsdashhi");
    }
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        AttackModule::clear_all(boma);
        ATTACK(agent, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT as u64, 0, Hash40::new("hip"), 9.0, 70, 67, 0, 67, 3.2, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT, true);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialsdashlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if from_spin_charge(boma) {
        return config::vanilla_acmd(agent, "game_specialsdashlw");
    }
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        AttackModule::clear_all(boma);
        ATTACK(agent, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT as u64, 0, Hash40::new("hip"), 6.0, 70, 70, 0, 65, 2.0, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_captured_same_time_attack(boma, *FIGHTER_SONIC_STATUS_SPECIAL_S_DASH_ATTACK_ID_DEFAULT, true);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn sound_specialsdashhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) && !from_spin_charge(boma) {
        PLAY_SE(agent, Hash40::new("se_common_fire_ll"));
    }
    config::vanilla_acmd(agent, "sound_specialsdashhi");
}

unsafe extern "C" fn sound_specialsdashlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) && !from_spin_charge(boma) {
        PLAY_SE(agent, Hash40::new("se_common_fire_ll"));
    }
    config::vanilla_acmd(agent, "sound_specialsdashlw");
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "sound_specialsdashlw", 3 => sound_specialsdashlw_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialsdashhi", 3 => sound_specialsdashhi_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwhold", 3 => game_specialairlwhold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhold", 2 => effect_specialairlwhold_c2, 3 => effect_specialairlwhold_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsendstart", 3 => game_specialairsendstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwhold", 3 => game_specialairlwhold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhold", 2 => effect_specialairlwhold_c2, 3 => effect_specialairlwhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnhoming", 2 => game_specialnhoming_c2, 3 => game_specialnhoming_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhoming", 2 => effect_specialnhoming_c2, 3 => effect_specialnhoming_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnhomingstart", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhomingstart", 2 => effect_specialnhomingstart_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnrebound", 2 => effect_specialnrebound_c2, 3 => effect_specialnrebound_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsdashattack", 3 => game_specialsdashattack_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsdashhi", 3 => game_specialsdashhi_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsdashhi", 2 => effect_specialsdashhi_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsdashhop", 2 => game_specialsdashhop_c2, 3 => game_specialsdashhop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsdashlw", 3 => game_specialsdashlw_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsdashlw", 2 => effect_specialsdashlw_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsendstart", 3 => game_specialairsendstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsspin", 3 => game_specialsspin_c3);
}

pub fn install_gimmickjump(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "effect_appear", 3 => effect_gimmickjump_appear_c3);
    config::custom_acmd!(agent, Special::Up, "game_fall", 2 => game_gimmickjump_fall_c2);
}
