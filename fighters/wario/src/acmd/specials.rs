use super::*;
use config::Special;
use smash::app::sv_animcmd::get_value_float;

unsafe extern "C" fn game_specialnopen_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnopenwait_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        GrabModule::set_rebound(boma, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        CATCH(agent, 0, Hash40::new("head"), 3.0, -2.0, 2.5, 1.0, None, None, None, *FIGHTER_STATUS_KIND_BITTEN_WARIO_START, *COLLISION_SITUATION_MASK_A);
        CATCH(agent, 1, Hash40::new("head"), 4.1, -2.0, 2.0, 1.5, None, None, None, *FIGHTER_STATUS_KIND_BITTEN_WARIO_START, *COLLISION_SITUATION_MASK_G);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 4.0, 45, 102, 0, 60, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 1.0, 361, 100, 0, 60, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
    if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_KIND) == *FIGHTER_KIND_KIRBY as u64 {
        if is_excute(agent) {
            SEARCH(agent, 0, 0, Hash40::new("head"), 4.5, -2.0, 5.0, 0.0, None, None, None, *COLLISION_KIND_MASK_ATTACK, *HIT_STATUS_MASK_ALL, 0, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false);
        }
    } else {
        if is_excute(agent) {
            SEARCH(agent, 0, 0, Hash40::new("head"), 6.0, -2.75, 2.75, 2.25, None, None, None, *COLLISION_KIND_MASK_ATTACK, *HIT_STATUS_MASK_ALL, 0, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false);
        }
    }
    if is_excute(agent) {
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_XLU);
        ATTACK(agent, 2, 0, Hash40::new("top"), 0.0, 160, 100, 0, 24, 6.5, 0.0, 7.5, 15.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 3, 0, Hash40::new("top"), 0.0, 160, 100, 0, 24, 8.5, 0.0, 7.5, 26.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        search!(agent, *MA_MSC_CMD_SEARCH_SET_OPPONENT, 0, 0, *COLLISION_TARGET_PROPERTY, *COLLISION_PROPERTY_MASK_REFLECT);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_N_FLAG_EAT_CHECK);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        GrabModule::set_rebound(boma, false);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
    }
}

unsafe extern "C" fn game_specialnbiteend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        CHECK_FINISH_CAMERA(agent, 12, 3);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        let target_object = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
        let target_hit_group = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
        let target_hit_no = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
        ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target_object, target_hit_group, target_hit_no);
    }
}

unsafe extern "C" fn effect_specialnopen_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("wario_kamitsuki_open"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    }
}

unsafe extern "C" fn effect_specialnopenwait_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_kamitsuki_vacuum"), Hash40::new("top"), 0, 6, -3, 0, 0, 0, 1.35, true);
    }
    frame(lua_state, 6.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn sound_specialnopen_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_wario_001"));
        PLAY_SE_REMAIN(agent, Hash40::new("se_wario_special_n02"));
    }
}

unsafe extern "C" fn game_specialnopen_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_N_FLAG_DISABLE_EAT_ITEM);
    }
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 4.0);
}

unsafe extern "C" fn game_specialnopenwait_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 2.0);
    if is_excute(agent) {
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_XLU);
    }
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 45, 74, 9, 0, 6.5, 0.0, 7.5, 12.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 20, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bind_extra"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BITE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 45, 100, 0, 60, 6.5, 0.0, 7.5, 12.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 20, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bind_extra"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BITE);
        ATTACK(agent, 2, 0, Hash40::new("top"), 6.0, 45, 100, 0, 30, 9.0, 0.0, 7.5, 22.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_slip"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BITE);
    }
}

unsafe extern "C" fn game_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnopen_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("wario_kamitsuki_open"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    }
}

unsafe extern "C" fn effect_specialnopenwait_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_kamitsuki_garlic"), Hash40::new("top"), 0, 6, 8, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 19.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_specialswheeliestart_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.4);
}

unsafe extern "C" fn game_specialswheelieend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.4);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_S_FLAG_WHEELIE_END);
    }
}

unsafe extern "C" fn game_specialsescape_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_S_FLAG_ESCAPE);
    }
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsescape_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_S_FLAG_ESCAPE);
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhijump_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 127, 100, 110, 0, 3.2, 0.0, 5.0, -1.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 127, 110, 110, 0, 3.2, 0.0, 5.0, 8.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 2, 0, Hash40::new("top"), 3.0, 127, 100, 90, 0, 3.2, 0.0, 11.0, -1.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 3, 0, Hash40::new("top"), 3.0, 127, 100, 90, 0, 3.2, 0.0, 11.0, 8.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 0.6, 366, 88, 130, 0, 4.6, 0.0, 7.0, 4.0, None, None, None, 0.48, 0.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
            ATTACK(agent, 1, 0, Hash40::new("top"), 0.65, 366, 88, 130, 0, 4.6, 0.0, 7.0, -3.0, None, None, None, 0.48, 0.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
            ATTACK(agent, 2, 0, Hash40::new("top"), 0.7, 366, 88, 130, 0, 4.6, 0.0, 13.0, 4.0, None, None, None, 0.48, 0.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
            ATTACK(agent, 3, 0, Hash40::new("top"), 0.75, 366, 88, 130, 0, 4.6, 0.0, 13.0, -3.0, None, None, None, 0.48, 0.3, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            AttackModule::clear_all(boma);
        }
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 33, 135, 0, 60, 6.5, 0.0, 13.0, 7.5, Some(0.0), Some(13.0), Some(-7.5), 1.76, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.0, 33, 135, 0, 60, 10.0, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 33.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_HI_FLAG_DISABLE_MOTION_ANGLE);
    }
}

unsafe extern "C" fn game_specialhijump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    wait(lua_state, 2.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 2.1, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 33.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_HI_FLAG_DISABLE_MOTION_ANGLE);
    }
    frame(lua_state, 41.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialhijump_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 2.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("wario_corkscrew_l_teal"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.2, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("wario_corkscrew_r_teal"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.2, true);
        }
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.941, 0.502, 0.314);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 26, 1, 0, 0, 0);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_spin_wind"), false, true);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("wario_corkscrew_burst_teal"), Hash40::new("top"), 0, 9, 0, 0, 90, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("wario_corkscrew_burst_teal"), false, true);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialhijump_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_bike_line"), Hash40::new("top"), 0, 0, 0, -90, 0, 0, 0.8, true);
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 2.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("wario_corkscrew_l"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("wario_corkscrew_r"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
        }
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.941, 0.502, 0.314);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 26, 1, 0, 0, 0);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("wario_bike_line"), false, true);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_speciallwsr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 16.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 50, 60, 0, 40, 15.0, 0.0, 4.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 43.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 73.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwsr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 16.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 70, 10, 0, 30, 15.5, 0.0, 4.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 1.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_slip"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 76.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwmr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 55, 60, 0, 45, 18.0, 0.0, 4.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 63.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwmr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.66667);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 70, 10, 0, 30, 16.0, 0.0, 4.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 1.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_slip"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 57.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwlr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 55, 60, 0, 55, 22.0, 0.0, 4.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_JUMP);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwlr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 13.0, 45, 68, 0, 50, 11.0, 0.0, 4.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_JUMP);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 48.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwflyr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 21.0, 45, 50, 0, 55, 26.0, 0.0, 3.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_JUMP);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_CRITICAL_HIT);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        WorkModule::off_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_CRITICAL_HIT);
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 70, 50, 0, 55, 8.0, 0.0, 9.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwflyr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.66667);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 35, 70, 0, 40, 11.0, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_JUMP);
        WorkModule::on_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_CRITICAL_HIT);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        WorkModule::off_flag(boma, *FIGHTER_WARIO_STATUS_SPECIAL_LW_FLAG_CRITICAL_HIT);
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 80, 100, 0, 0, 7.0, 0.0, 9.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_LL, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.7);
    frame(lua_state, 60.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_speciallwsr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 13.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s_grey"), Hash40::new("top"), 0, 0, 0, 0, 100, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s_grey"), Hash40::new("top"), 0, 0, 0, 0, -100, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
}

unsafe extern "C" fn effect_speciallwsr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 13.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s"), Hash40::new("top"), 0, 0, 0, 0, 100, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s"), Hash40::new("top"), 0, 0, 0, 0, -100, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
}

unsafe extern "C" fn effect_specialairlwsr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 15.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s_grey"), Hash40::new("top"), 0, -1.5, 0, 0, 100, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s_grey"), Hash40::new("top"), 0, -1.5, 0, 0, -100, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
}

unsafe extern "C" fn effect_specialairlwsr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 15.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s"), Hash40::new("top"), 0, -1.5, 0, 0, 100, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_s"), Hash40::new("top"), 0, -1.5, 0, 0, -100, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
}

unsafe extern "C" fn effect_speciallwmr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m_grey"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m_grey"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 27, 1, 0, 0, 0);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 41.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwmr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 27, 1, 0, 0, 0);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 41.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairlwmr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m_grey"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m_grey"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 27, 1, 0, 0, 0);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 41.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairlwmr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_m"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 27, 1, 0, 0, 0);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 41.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwlr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_l_grey"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_l_grey"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_ppe_l_2_pink"), Hash40::new("hip"), 1, -3, 0, 0, 0, 0, 1.5, true);
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 15, 1, 0, 0, 0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwlr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_l"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_l"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_ppe_l_2"), Hash40::new("hip"), 1, -3, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
        LAST_EFFECT_SET_ALPHA(agent, 0.6);
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 15, 1, 0, 0, 0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwflyr_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("wario_ppe_flash"), Hash40::new("hip"), 1, -3, 0, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_3_pink"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_3_pink"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_ppe_fly_2_pink"), Hash40::new("hip"), 1, -3, 0, 0, 0, 0, 1.5, true);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_grey"), Hash40::new("top"), 0, -4, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_grey"), Hash40::new("top"), 0, -4, 0, 0, -90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.6, 0.9);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 25, 1, 0, 0, 0);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwflyr_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("wario_ppe_flash"), Hash40::new("hip"), 1, -3, 0, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_3"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly_3"), Hash40::new("top"), 0, 0, 0, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("wario_ppe_fly_2"), Hash40::new("hip"), 1, -3, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
        LAST_EFFECT_SET_ALPHA(agent, 0.6);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, -5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly"), Hash40::new("top"), 0, -4, 0, 0, 90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("wario_ppe_fly"), Hash40::new("top"), 0, -4, 0, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_RATE(agent, 2.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.745);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.502, 0, 0.314);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 25, 1, 0, 0, 0);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnopen", 2 => game_specialnopen_c2, 3 => game_specialnopen_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnopen", 2 => game_specialnopen_c2, 3 => game_specialnopen_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnopenwait", 2 => game_specialnopenwait_c2, 3 => game_specialnopenwait_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnopenwait", 2 => game_specialnopenwait_c2, 3 => game_specialnopenwait_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnbiteend", 2 => game_specialnbiteend_c2);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnbiteend", 2 => game_specialnbiteend_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnopen", 2 => effect_specialnopen_c2, 3 => effect_specialnopen_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnopen", 2 => effect_specialnopen_c2, 3 => effect_specialnopen_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnopenwait", 2 => effect_specialnopenwait_c2, 3 => effect_specialnopenwait_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnopenwait", 2 => effect_specialnopenwait_c2, 3 => effect_specialnopenwait_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnopen", 2 => sound_specialnopen_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnopen", 2 => sound_specialnopen_c2);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 3 => game_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnend", 3 => game_specialnend_c3);

    config::custom_acmd!(agent, Special::Side, "game_specialswheeliestart", 2 => game_specialswheeliestart_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialswheelieend", 2 => game_specialswheelieend_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsescape", 2 => game_specialsescape_c2, 3 => game_specialsescape_c3);

    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialhistart_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhijump", 2 => game_specialhijump_c2, 3 => game_specialhijump_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhijump", 2 => effect_specialhijump_c2, 3 => effect_specialhijump_c3);

    config::custom_acmd!(agent, Special::Down, "game_speciallwsr", 2 => game_speciallwsr_c2, 3 => game_speciallwsr_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwsr", 2 => game_speciallwsr_c2, 3 => game_speciallwsr_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwmr", 2 => game_speciallwmr_c2, 3 => game_speciallwmr_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwmr", 2 => game_speciallwmr_c2, 3 => game_speciallwmr_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwlr", 2 => game_speciallwlr_c2, 3 => game_speciallwlr_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwlr", 2 => game_speciallwlr_c2, 3 => game_speciallwlr_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwflyr", 2 => game_speciallwflyr_c2, 3 => game_speciallwflyr_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwflyr", 2 => game_speciallwflyr_c2, 3 => game_speciallwflyr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwsr", 2 => effect_speciallwsr_c2, 3 => effect_speciallwsr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwsr", 2 => effect_specialairlwsr_c2, 3 => effect_specialairlwsr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwmr", 2 => effect_speciallwmr_c2, 3 => effect_speciallwmr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwmr", 2 => effect_specialairlwmr_c2, 3 => effect_specialairlwmr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwlr", 2 => effect_speciallwlr_c2, 3 => effect_speciallwlr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwlr", 2 => effect_speciallwlr_c2, 3 => effect_speciallwlr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwflyr", 2 => effect_speciallwflyr_c2, 3 => effect_speciallwflyr_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwflyr", 2 => effect_speciallwflyr_c2, 3 => effect_speciallwflyr_c3);
}
