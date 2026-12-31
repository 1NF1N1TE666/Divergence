use super::*;
use config::Special;

unsafe extern "C" fn game_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
    }
}

unsafe extern "C" fn game_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
    }
}

unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0, 90, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("rot"), 0, -8, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0, 90, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 0, 0, 90, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn game_specialairhiend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.4);
}

unsafe extern "C" fn game_specialairhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialairhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0, 90, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 0, 0, 90, 0, 0, 1.3, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_pump_splash"), false, true);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_pump_line"), false, true);
    }
}

unsafe extern "C" fn game_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 14.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
    }
    frame(lua_state, 38.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.29, 361, 95, 0, 55, 12.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 7.43, 361, 95, 0, 60, 19.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 41.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.0);
    }
    frame(lua_state, 51.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_SHIELD);
    }
    frame(lua_state, 38.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_SHIELD);
    }
    frame(lua_state, 57.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 65.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_migawari"), Hash40::new("top"), 0, 11, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0, 0, 0.471);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.294, 0, 0.392);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_migawari_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_migawari"), Hash40::new("top"), 0, 11, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_l01"));
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_l02"));
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_gekkouga_004"));
        PLAY_SE_REMAIN(agent, Hash40::new("se_gekkouga_special_l01"));
    }
}

unsafe extern "C" fn game_specialairlwattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_ATTACK_UP) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 16.71, 90, 62, 0, 75, 8.5, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legl"), 16.71, 90, 62, 0, 75, 7.0, 2.5, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_force_reaction(boma, 0, true, false);
            AttackModule::set_force_reaction(boma, 1, true, false);
        } else if WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_ATTACK_UP_SIDE) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 15.69, 60, 62, 0, 85, 7.5, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legl"), 15.69, 60, 62, 0, 85, 6.0, 2.5, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_force_reaction(boma, 0, true, false);
            AttackModule::set_force_reaction(boma, 1, true, false);
        } else if WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_ATTACK_SIDE) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 15.00, 361, 55, 0, 85, 6.0, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legl"), 15.00, 361, 55, 0, 85, 5.0, 2.5, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_force_reaction(boma, 0, true, false);
            AttackModule::set_force_reaction(boma, 1, true, false);
        } else if WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_ATTACK_DOWN_SIDE) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 15.69, 25, 55, 0, 85, 7.5, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legl"), 15.69, 25, 55, 0, 85, 6.0, 2.5, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_force_reaction(boma, 0, true, false);
            AttackModule::set_force_reaction(boma, 1, true, false);
        } else if WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_ATTACK_DOWN) {
            ATTACK(agent, 0, 0, Hash40::new("legl"), 16.71, 270, 42, 0, 38, 8.5, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            ATTACK(agent, 1, 0, Hash40::new("legl"), 16.71, 45, 62, 0, 75, 8.5, 10.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
            AttackModule::set_force_reaction(boma, 0, true, false);
            AttackModule::set_force_reaction(boma, 1, true, false);
        }
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairlwattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0);
    }
    frame(lua_state, 2.0);
    if !WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_APPEAR_EFFECT_1) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("gekkouga_migawari_appearance"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 1.3);
            WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_APPEAR_EFFECT_1);
        }
        }
    frame(lua_state, 3.0);
    if !WorkModule::is_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_APPEAR_EFFECT_2) {
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("top"), 0, 10, 17, 0, 180, 0, 1, true);
            WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_LW_FLAG_APPEAR_EFFECT_2);
        }
        }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_line"), Hash40::new("rot"), 0, -1, -3, 0, 0, 0, 1.3, true);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_erace_smoke"), Hash40::new("toel"), 0, 0, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.341, 0.475, 1.0);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("legl"), 8, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairlwend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 2.38095);
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn sound_specialairnhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
}

unsafe extern "C" fn game_specialairnmaxshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnmaxshot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn sound_specialairnshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("vc_gekkouga_002_01"));
    }
}

unsafe extern "C" fn game_specialairnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_SHURIKEN, false, -1);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_SHURIKEN, false, -1);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn sound_specialairsattack_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
}

unsafe extern "C" fn sound_specialairsattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
}

unsafe extern "C" fn game_specialairsattackb_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 17.00, 55, 103, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsattackb_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.5, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.00, 60, 92, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairsattackb_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.314);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialairsattackb_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
        SoundModule::set_se_pitch_ratio(boma, Hash40::new("se_gekkouga_special_s03"), 0.61);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
}

unsafe extern "C" fn sound_specialairsattackb_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
        SoundModule::set_se_pitch_ratio(boma, Hash40::new("se_gekkouga_special_s03"), 0.37);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s03"));
    }
}

unsafe extern "C" fn game_specialairsattackf_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.00, 43, 104, 0, 65, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsattackf_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.5, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.00, 68, 92, 0, 65, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairsattackf_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.314);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairsendb_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn game_specialairsendf_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn effect_specialhi2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0.7, 90, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 0, 0, 90, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn effect_specialhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 0, 0, 90, 0, 0, 1.3, true);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("gekkouga_pump_line"), false, true);
    }
}

unsafe extern "C" fn effect_specialhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_migawari"), Hash40::new("top"), 6, 11, 5, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 1, 1, 0.745);
    }
    wait(lua_state, 1.0);
    for _ in 0..5 {
        if is_excute(agent) {
            FLASH(agent, 0.706, 0.706, 0.706, 0.51);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 0, 0.588, 1, 0.471);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
        }
}

unsafe extern "C" fn game_speciallwbound_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwlanding_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_hold"), Hash40::new("haver"), -0.00001, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_specialnmaxshot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialnmaxshot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("havel"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialnshot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("havel"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_start"), Hash40::new("top"), 0, 0, -3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.1);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_start"), Hash40::new("top"), 0, 0, -3, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.7);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s02"));
    }
}

unsafe extern "C" fn sound_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_gekkouga_special_s02"));
    }
}

unsafe extern "C" fn game_specialsattackb_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 17.00, 55, 103, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsattackb_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.00, 60, 92, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsattackf_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.00, 43, 104, 0, 65, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsattackf_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.00, 68, 92, 0, 65, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhi_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("hip"), 3.0, 270, 103, 0, 40, 4.8, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_WATER, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
        ATTACK(agent, 0, 0, Hash40::new("hip"), 2.0, 270, 103, 35, 0, 3.2, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_WATER, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
    }
}

unsafe extern "C" fn game_specialhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 5.0, 361, 100, 0, 30, 2.5, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_WATER, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_WATER, false, -1);
    }
}

unsafe extern "C" fn game_specialhistart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.5);
}

unsafe extern "C" fn effect_specialhi_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0, 90, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 20, 0, 90, 0, 0, 1.2, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
}

unsafe extern "C" fn effect_specialhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_splash"), Hash40::new("rot"), 0, -8, 0, 90, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_pump_line"), Hash40::new("rot"), 0, 20, 0, 90, 0, 0, 1.2, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -3, 0, 90, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.85, 1.0);
    }
}

unsafe extern "C" fn game_specialnstart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.58);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_SHURIKEN, false, -1);
    }
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.94);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_GEKKOUGA_GENERATE_ARTICLE_SHURIKEN, false, -1);
    }
}

unsafe extern "C" fn game_specialnshot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    FT_MOTION_RATE(agent, 0.9);
}

unsafe extern "C" fn game_specialnshot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.8);
}

unsafe extern "C" fn effect_specialnshot_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnshot_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnshot_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
    }
}

unsafe extern "C" fn effect_specialnmaxshot_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnmaxshot_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.3, true);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnmaxshot_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn effect_specialnhold_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_hold"), Hash40::new("haver"), -0.00001, 0, 0, 0, 0, 0, 1, true);
    }
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.6, true);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 4, 0, 8, 0, 0, 0, true);
    }
    wait(agent.lua_state_agent, 5.0);
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.8, true);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 4, 0, 8, 0, 0, 0, true);
    }
    wait(agent.lua_state_agent, 5.0);
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 4, 0, 8, 0, 0, 0, true);
    }
    wait(agent.lua_state_agent, 5.0);
    loop {
        wait(agent.lua_state_agent, 5.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -7, 0, 0, 0, 1, 4, 0, 8, 0, 0, 0, true);
        }
        wait(agent.lua_state_agent, 5.0);
    }
}

unsafe extern "C" fn effect_specialairnhold_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_mizusyuriken_hold"), Hash40::new("haver"), -0.00001, 0, 0, 0, 0, 0, 1, true);
    }
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
    wait(agent.lua_state_agent, 5.0);
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    wait(agent.lua_state_agent, 5.0);
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
    }
    wait(agent.lua_state_agent, 5.0);
    loop {
        wait(agent.lua_state_agent, 5.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("gekkouga_net_spark"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1.0, true);
        }
        wait(agent.lua_state_agent, 5.0);
    }
}

unsafe extern "C" fn game_specialnmaxshot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_N_WORK_FLAG_SHURIKEN_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.45);
}

unsafe fn speed_lines(agent: &mut L2CAgentBase, scale: f32, dir: f32) {
    let turn = 90.0 + 90.0 * dir;
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3, -2.0 * dir, 0, turn, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -5.0 * dir, 0, turn, 0, scale * 1.2, true);
    LAST_EFFECT_SET_COLOR(agent, 0.75, 0.88, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 13, -2.0 * dir, 0, turn, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
}

unsafe extern "C" fn game_specials_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_GEKKOUGA_STATUS_SPECIAL_S_FLAG_RESET_GRAVITY);
    }
}

unsafe extern "C" fn effect_specials_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_start"), Hash40::new("top"), 0, 0, -3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.35);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 0.8, 0.1, 0.7);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsattackf_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.7);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 11.7, 36, 93, 0, 55, 9.2, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(4.6), 2.6, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialairsattackf_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.7);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 11.7, 36, 91, 0, 55, 9.2, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(4.6), 2.6, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialsattackb_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.7);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 48, 92, 0, 54, 8.7, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-2.1), 2.6, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialairsattackb_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.7);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 48, 90, 0, 54, 8.7, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-2.1), 2.6, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn effect_specialsattackf_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, 12, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 9, 12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairsattackf_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, 12, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 9, 12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialsattackb_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, -12, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 9, -12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairsattackb_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, -12, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 9, -12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsendf_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.78);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsendf_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.77);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsendb_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.78);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsendb_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.77);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe fn shadow_full(agent: &mut L2CAgentBase) -> bool {
    let boma = agent.module_accessor;
    WorkModule::get_float(boma, *FIGHTER_GEKKOUGA_INSTANCE_WORK_ID_FLOAT_SPECIAL_S_OFFSET_X).abs() >= WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("warp_distance_max")) - 1.0
}

unsafe extern "C" fn effect_specials_c6(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_start"), Hash40::new("top"), 0, 0, -3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.1);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("handr"), 0, 0, 0, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.7);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsattackf_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    FT_MOTION_RATE(agent, if full { 0.55 } else { 1.1 });
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 121, 79, 0, 59, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 7.8, 121, 104, 0, 59, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackf_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 9.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 12.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 15.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
}

unsafe extern "C" fn game_specialairsattackf_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, if full { 0.55 } else { 1.1 });
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 121, 79, 0, 59, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 7.8, 121, 104, 0, 59, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackf_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 9.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 12.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 15.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 12.5, 14.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
}

unsafe extern "C" fn game_specialsattackb_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    FT_MOTION_RATE(agent, if full { 0.55 } else { 1.1 });
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 9.6, 133, 80, 0, 60, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 9.4, 133, 104, 0, 61, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackb_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 9.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 12.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 15.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
}

unsafe extern "C" fn game_specialairsattackb_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, if full { 0.55 } else { 1.1 });
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 9.6, 133, 80, 0, 60, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 9.4, 133, 104, 0, 61, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        }
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackb_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = shadow_full(agent);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 9.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 12.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 15.0);
    if full {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8.25, -13.5, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
        }
    }
}

unsafe extern "C" fn game_specialsattackf_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 13.9, 36, 103, 0, 68, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackf_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specialsattackf");
}

unsafe extern "C" fn game_specialairsattackf_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 13.9, 36, 103, 0, 68, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackf_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specialairsattackf");
}

unsafe extern "C" fn game_specialsattackb_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 16.7, 48, 99, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackb_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specialsattackb");
}

unsafe extern "C" fn game_specialairsattackb_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 16.7, 48, 99, 0, 65, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackb_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specialairsattackb");
}

unsafe extern "C" fn game_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.79);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.79);
}

unsafe extern "C" fn game_specialsattackf_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (damage, kbg, bkb) = if shadow_full(agent) { (8.6, 102, 54) } else { (6.7, 109, 61) };
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 30, kbg, 0, bkb, 8.5, 0.0, 16.0, 17.5, Some(0.0), Some(9.0), Some(17.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialsattackb_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (damage, kbg, bkb) = if shadow_full(agent) { (10.3, 101, 55) } else { (8.0, 110, 62) };
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 30, kbg, 0, bkb, 8.0, 0.0, 8.0, -18.0, Some(0.0), Some(8.5), Some(-15.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairsattackf_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (damage, kbg, bkb) = if shadow_full(agent) { (8.6, 102, 54) } else { (6.7, 109, 61) };
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 30, kbg, 0, bkb, 8.5, 0.0, 16.0, 17.5, Some(0.0), Some(9.0), Some(17.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairsattackb_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (damage, kbg, bkb) = if shadow_full(agent) { (10.3, 101, 55) } else { (8.0, 110, 62) };
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 30, kbg, 0, bkb, 8.0, 0.0, 8.0, -18.0, Some(0.0), Some(8.5), Some(-15.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialsattackf_c8(agent: &mut L2CAgentBase) {
    let (damage, kbg, bkb) = if shadow_full(agent) { (9.5, 103, 58) } else { (8.3, 106, 61) };
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 36, kbg, 0, bkb, 8.5, 0.0, 16.0, 17.5, Some(0.0), Some(9.0), Some(17.5), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.59);
}

unsafe extern "C" fn effect_specialsattackf_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialsattackb_c8(agent: &mut L2CAgentBase) {
    let (damage, kbg, bkb) = if shadow_full(agent) { (11.4, 103, 58) } else { (10.0, 106, 61) };
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 48, kbg, 0, bkb, 8.0, 0.0, 8.0, -18.0, Some(0.0), Some(8.5), Some(-15.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.59);
}

unsafe extern "C" fn effect_specialsattackb_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialairsattackf_c8(agent: &mut L2CAgentBase) {
    let (damage, kbg, bkb) = if shadow_full(agent) { (9.5, 103, 58) } else { (8.3, 106, 61) };
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0.9, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 36, kbg, 0, bkb, 8.5, 0.0, 16.0, 17.5, Some(0.0), Some(9.0), Some(17.5), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.47);
}

unsafe extern "C" fn effect_specialairsattackf_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialairsattackb_c8(agent: &mut L2CAgentBase) {
    let (damage, kbg, bkb) = if shadow_full(agent) { (11.4, 103, 58) } else { (10.0, 106, 61) };
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0.9, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 48, kbg, 0, bkb, 8.0, 0.0, 8.0, -18.0, Some(0.0), Some(8.5), Some(-15.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.47);
}

unsafe extern "C" fn effect_specialairsattackb_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialsendf_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.165);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialsendb_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.165);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsendf_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.075);
}

unsafe extern "C" fn game_specialairsendb_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.075);
}

unsafe extern "C" fn game_specialsattackf_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 8.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.3, 367, 126, 80, 0, 12.8, 0.0, 17.0, 16.5, Some(0.0), Some(10.0), Some(16.5), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.3, 36, 100, 0, 111, 20.2, 0.0, 17.0, 16.5, Some(0.0), Some(10.0), Some(16.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialsattackf_c9(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 6.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn game_specialairsattackf_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 8.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.3, 367, 126, 80, 0, 12.8, 0.0, 17.0, 16.5, Some(0.0), Some(10.0), Some(16.5), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.3, 36, 100, 0, 111, 20.2, 0.0, 17.0, 16.5, Some(0.0), Some(10.0), Some(16.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialairsattackf_c9(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 6.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn game_specialsattackb_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 8.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.3, 367, 126, 80, 0, 12.0, 0.0, 9.0, -13.0, Some(0.0), Some(9.5), Some(-10.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.8, 48, 125, 0, 109, 19.0, 0.0, 9.0, -13.0, Some(0.0), Some(9.5), Some(-10.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialsattackb_c9(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 6.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn game_specialairsattackb_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 8.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.3, 367, 126, 80, 0, 12.0, 0.0, 9.0, -13.0, Some(0.0), Some(9.5), Some(-10.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.8, 48, 125, 0, 109, 19.0, 0.0, 9.0, -13.0, Some(0.0), Some(9.5), Some(-10.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialairsattackb_c9(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 6.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 6.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.25);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 7.5);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.75);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn game_specialsend_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.95);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}
unsafe extern "C" fn game_specialairsend_c9(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.26);
}
unsafe extern "C" fn effect_specials_c9(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specials");
}
unsafe extern "C" fn game_specialsattackf_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.45);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 45, 118, 0, 103, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 6.4);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.3, 36, 100, 0, 80, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.7, 36, 77, 0, 42, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.8);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.9, 36, 52, 0, 29, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackf_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    for _ in 0..5 {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.471);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.196);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 0.2);
    }
}

unsafe extern "C" fn game_specialairsattackf_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 0.45);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 45, 118, 0, 103, 8.5, 0.0, 16.0, 14.5, Some(0.0), Some(9.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 6.4);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.3, 36, 100, 0, 80, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.7, 36, 77, 0, 42, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.8);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.9, 36, 52, 0, 29, 8.5, 0.0, 15.0, 14.5, Some(0.0), Some(8.0), Some(14.5), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackf_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("gekkouga_kageuchi_arc"), Hash40::new("top"), 0, 14, 4, 0, -70, 120, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    for _ in 0..5 {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.471);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.196);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 0.2);
    }
}

unsafe extern "C" fn game_specialsattackb_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.45);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 16.8, 45, 111, 0, 101, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 6.4);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 11.2, 48, 100, 0, 80, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.6, 48, 79, 0, 43, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.8);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.2, 48, 58, 0, 29, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialsattackb_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 180, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    for _ in 0..5 {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.471);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.196);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 0.2);
    }
}

unsafe extern "C" fn game_specialairsattackb_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    FT_MOTION_RATE(agent, 0.45);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 16.8, 45, 111, 0, 101, 8.0, 0.0, 8.0, -15.0, Some(0.0), Some(8.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 6.4);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 11.2, 48, 100, 0, 80, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.6, 48, 79, 0, 43, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 7.8);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.2, 48, 58, 0, 29, 8.0, 0.0, 7.0, -15.0, Some(0.0), Some(7.5), Some(-12.0), 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairsattackb_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("gekkouga_kageuchi_warp_end"), Hash40::new("top"), 0, 7, -1, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("gekkouga_kageuchi_line"), Hash40::new("gekkouga_kageuchi_line"), Hash40::new("top"), 2, 13, 8, 0, -170, 70, 1.2, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"), Hash40::new("top"), -20, 7.5, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false, *EF_FLIP_NONE, 0.8);
    }
    for _ in 0..5 {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.471);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.196);
        }
        wait(lua_state, 0.2);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 0.2);
    }
}

unsafe extern "C" fn effect_specials_c10(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specials");
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialairhi_c2, 3 => game_specialairhi_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 4 => effect_specialhi_c4, 5 => effect_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 2 => game_specialairhiend_c2, 3 => game_specialairhiend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhiend", 3 => effect_specialairhiend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_specialairlw_c2, 3 => game_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_specialairlw_c2, 3 => effect_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => sound_specialairlw_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwattack", 3 => game_specialairlwattack_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwattack", 3 => effect_specialairlwattack_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwend", 3 => game_specialairlwend_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnhold", 3 => sound_specialairnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnmaxshot", 2 => game_specialairnmaxshot_c2, 3 => game_specialairnmaxshot_c3, 4 => game_specialnshot_c4, 5 => game_specialnmaxshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshot", 2 => game_specialairnshot_c2, 3 => game_specialairnmaxshot_c3, 4 => game_specialnshot_c4, 5 => game_specialnshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnshot", 2 => sound_specialairnshot_c2, 3 => sound_specialairnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialairnstart_c2, 3 => game_specialairnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsattack", 2 => sound_specialairsattack_c2, 3 => sound_specialairsattack_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsattackb", 2 => game_specialairsattackb_c2, 3 => game_specialairsattackb_c3, 4 => game_specialairsattackb_c4, 5 => game_specialairsattackb_c5, 6 => game_specialairsattackb_c6, 7 => game_specialairsattackb_c7, 8 => game_specialairsattackb_c8, 9 => game_specialairsattackb_c9, 10 => game_specialairsattackb_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsattackb", 2 => effect_specialairsattackb_c2, 4 => effect_specialairsattackb_c4, 5 => effect_specialairsattackb_c5, 6 => effect_specialairsattackb_c6, 8 => effect_specialairsattackb_c8, 9 => effect_specialairsattackb_c9, 10 => effect_specialairsattackb_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsattackb", 2 => sound_specialairsattackb_c2, 3 => sound_specialairsattackb_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsattackf", 2 => game_specialairsattackf_c2, 3 => game_specialairsattackf_c3, 4 => game_specialairsattackf_c4, 5 => game_specialairsattackf_c5, 6 => game_specialairsattackf_c6, 7 => game_specialairsattackf_c7, 8 => game_specialairsattackf_c8, 9 => game_specialairsattackf_c9, 10 => game_specialairsattackf_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsattackf", 2 => effect_specialairsattackf_c2, 4 => effect_specialairsattackf_c4, 5 => effect_specialairsattackf_c5, 6 => effect_specialairsattackf_c6, 8 => effect_specialairsattackf_c8, 9 => effect_specialairsattackf_c9, 10 => effect_specialairsattackf_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsattackf", 2 => sound_specialairsattackb_c2, 3 => sound_specialairsattackb_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsendb", 2 => game_specialairsendb_c2, 4 => game_specialairsendb_c4, 5 => game_specialairsend_c5, 8 => game_specialairsendb_c8, 9 => game_specialairsend_c9);
    config::custom_acmd!(agent, Special::Side, "game_specialairsendf", 2 => game_specialairsendf_c2, 4 => game_specialairsendf_c4, 5 => game_specialairsend_c5, 8 => game_specialairsendf_c8, 9 => game_specialairsend_c9);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialairhi_c2, 3 => game_specialairhi_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 4 => effect_specialhi_c4, 5 => effect_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialairhi_c2, 3 => game_specialairhi_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 3 => effect_specialhi2_c3, 4 => effect_specialhi_c4, 5 => effect_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiend", 3 => effect_specialhiend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 3 => effect_specialhistart_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_specialairlw_c2, 3 => game_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_specialairlw_c2, 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => sound_specialairlw_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallwattack", 3 => game_specialairlwattack_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwattack", 3 => effect_specialairlwattack_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwbound", 3 => game_speciallwbound_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwlanding", 3 => game_speciallwlanding_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhold", 3 => effect_specialnhold_c3, 5 => effect_specialnhold_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnhold", 5 => effect_specialairnhold_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshot", 5 => effect_specialairnshot_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnmaxshot", 5 => effect_specialairnmaxshot_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnmaxshot", 2 => game_specialairnmaxshot_c2, 3 => game_specialairnmaxshot_c3, 4 => game_specialnshot_c4, 5 => game_specialnmaxshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnmaxshot", 2 => effect_specialnmaxshot_c2, 3 => effect_specialnmaxshot_c3, 4 => effect_specialnmaxshot_c4, 5 => effect_specialnmaxshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshot", 2 => game_specialairnshot_c2, 3 => game_specialairnmaxshot_c3, 4 => game_specialnshot_c4, 5 => game_specialnshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshot", 2 => effect_specialnmaxshot_c2, 3 => effect_specialnshot_c3, 4 => effect_specialnshot_c4, 5 => effect_specialnshot_c5);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnshot", 2 => sound_specialairnshot_c2);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialairnstart_c2, 3 => game_specialairnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3, 4 => effect_specials_c4, 6 => effect_specials_c6, 9 => effect_specials_c9, 10 => effect_specials_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 2 => sound_specials_c2, 3 => sound_specials_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialsattack", 2 => sound_specialairsattack_c2, 3 => sound_specialairsattack_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsattackb", 2 => game_specialsattackb_c2, 3 => game_specialsattackb_c3, 4 => game_specialsattackb_c4, 5 => game_specialsattackb_c5, 6 => game_specialsattackb_c6, 7 => game_specialsattackb_c7, 8 => game_specialsattackb_c8, 9 => game_specialsattackb_c9, 10 => game_specialsattackb_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialsattackb", 2 => effect_specialairsattackb_c2, 4 => effect_specialsattackb_c4, 5 => effect_specialsattackb_c5, 6 => effect_specialsattackb_c6, 8 => effect_specialsattackb_c8, 9 => effect_specialsattackb_c9, 10 => effect_specialsattackb_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specialsattackb", 2 => sound_specialairsattackb_c2, 3 => sound_specialairsattackb_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsattackf", 2 => game_specialsattackf_c2, 3 => game_specialsattackf_c3, 4 => game_specialsattackf_c4, 5 => game_specialsattackf_c5, 6 => game_specialsattackf_c6, 7 => game_specialsattackf_c7, 8 => game_specialsattackf_c8, 9 => game_specialsattackf_c9, 10 => game_specialsattackf_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialsattackf", 2 => effect_specialairsattackf_c2, 4 => effect_specialsattackf_c4, 5 => effect_specialsattackf_c5, 6 => effect_specialsattackf_c6, 8 => effect_specialsattackf_c8, 9 => effect_specialsattackf_c9, 10 => effect_specialsattackf_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specialsattackf", 2 => sound_specialairsattackb_c2, 3 => sound_specialairsattackb_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsendb", 2 => game_specialairsendb_c2, 4 => game_specialsendb_c4, 5 => game_specialsend_c5, 8 => game_specialsendb_c8, 9 => game_specialsend_c9);
    config::custom_acmd!(agent, Special::Side, "game_specialsendf", 2 => game_specialairsendf_c2, 4 => game_specialsendf_c4, 5 => game_specialsend_c5, 8 => game_specialsendf_c8, 9 => game_specialsend_c9);
    config::custom_acmd!(agent, Special::Side, "game_specials", 4 => game_specials_c4);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 4 => game_specialhistart_c4, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 4 => game_specialhistart_c4, _ => acmd_stub);
}
