use super::*;
use config::Special;

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.49, 361, 79, 0, 71, 12.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.39, 361, 70, 0, 77, 19.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0, 0, 0.471);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.294, 0, 0.392);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_edge_special_l01_01"));
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("vc_edge_special_l01"));
        }
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
    }
}

unsafe extern "C" fn game_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.373);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
}

unsafe extern "C" fn game_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.49, 361, 79, 0, 71, 12.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.39, 361, 70, 0, 77, 19.0, 0.0, 6.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.0);
    }
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..4 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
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

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.667);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 3.333);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.146);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.318);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 1.146);
    }
}

unsafe extern "C" fn effect_speciallw_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..2 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn sound_speciallw_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_edge_special_l01_01"));
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_elec_m_damage"));
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("vc_edge_special_l01"));
        }
    }
}

unsafe extern "C" fn game_speciallw_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.333);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 0.45);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 0.833);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.956);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 0.833);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.542);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.773);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 1.542);
    }
}

unsafe extern "C" fn effect_speciallw_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..3 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 1, 0, 0, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_speciallw_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.333);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 5.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.956);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 11.333);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 5.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.958);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.102);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 0.958);
    }
}

unsafe extern "C" fn effect_speciallw_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..3 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 0.118, 1, 0.118, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_speciallw_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.0);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.511);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 2.0);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 1.0);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.0);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.15);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 1.0);
    }
}

unsafe extern "C" fn effect_speciallw_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..3 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 0.196, 0.235, 1, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_speciallw_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.833);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 0.85);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 4.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 4.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        FT_MOTION_RATE(agent, 0.956);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 3.333);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.958);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.102);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 0.958);
    }
}

unsafe extern "C" fn effect_speciallwhit_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 11, -6, 0, 180, 0, 1.2, true);
        }
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield"), true, true);
    }
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success1"), Hash40::new("top"), 0, 21.4, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success2"), Hash40::new("top"), 0, 18.1, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success3"), Hash40::new("top"), 0, 14.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success4"), Hash40::new("top"), 0, 11.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success5"), Hash40::new("top"), 0, 8, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success6"), Hash40::new("top"), 0, 4.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success7"), Hash40::new("top"), 0, 1.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, false);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success1"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success2"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success3"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success4"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success5"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success6"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success7"), false, false);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end_l"), Hash40::new("top"), 0, 21.4, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end1_l"), Hash40::new("top"), 0, 18.1, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end2_l"), Hash40::new("top"), 0, 14.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end3_l"), Hash40::new("top"), 0, 11.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end4_l"), Hash40::new("top"), 0, 8, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end5_l"), Hash40::new("top"), 0, 4.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end6_l"), Hash40::new("top"), 0, 1.3, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success1"), Hash40::new("top"), 0, 21.4, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success2"), Hash40::new("top"), 0, 18.1, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success3"), Hash40::new("top"), 0, 14.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success4"), Hash40::new("top"), 0, 11.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success5"), Hash40::new("top"), 0, 8, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success6"), Hash40::new("top"), 0, 4.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success7"), Hash40::new("top"), 0, 1.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, false);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success1"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success2"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success3"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success4"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success5"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success6"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success7"), false, false);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end"), Hash40::new("top"), 0, 21.4, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end1"), Hash40::new("top"), 0, 18.1, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end2"), Hash40::new("top"), 0, 14.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end3"), Hash40::new("top"), 0, 11.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end4"), Hash40::new("top"), 0, 8, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end5"), Hash40::new("top"), 0, 4.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end6"), Hash40::new("top"), 0, 1.3, 9, 0, -125, 0, 0.85, true);
        }
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialairlwhit_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 4.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 2.6, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        FT_MOTION_RATE(agent, 0.956);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 3.333);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 1.667);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 0.958);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.102);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 0.958);
    }
}

unsafe extern "C" fn effect_speciallw_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..4 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 0.784, 0.784, 0, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_speciallw_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 1.0);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.0);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 2.0);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 1.0);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.458);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.677);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 1.458);
    }
}

unsafe extern "C" fn effect_speciallw_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_start"), Hash40::new("waist"), 2, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 6.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, true);
        }
    }
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..2 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 0.196, 0.235, 1, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_speciallw_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if app::sv_math::rand(hash40("fighter"), 2) == 0 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_VOICE);
        }
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 11.0, 3.0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    FT_MOTION_RATE(agent, 0.65);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 3.0);
    }
}

unsafe extern "C" fn game_speciallwhit_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_SHIELD, 0, *FIGHTER_EDGE_SHIELD_GROUP_KIND_SPECIAL_LW);
    }
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            WHOLE_HIT(agent, *HIT_STATUS_XLU);
        }
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 2.167);
        frame(lua_state, 3.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 4.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        frame(lua_state, 5.0);
        if is_excute(agent) {
            SET_SPEED_EX(agent, 0.5, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.022);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 12.0);
        if is_excute(agent) {
            WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        }
        frame(lua_state, 26.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 28.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        frame(lua_state, 1.0);
        FT_MOTION_RATE(agent, 4.333);
        frame(lua_state, 5.0);
        FT_MOTION_RATE(agent, 2.167);
        frame(lua_state, 7.0);
        FT_MOTION_RATE(agent, 1.292);
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_EDGE_GENERATE_ARTICLE_FLASH, false, -1);
        }
        frame(lua_state, 15.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_CONTROL_X);
        }
        frame(lua_state, 20.0);
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_ENABLE_FALL_SPEED);
        }
        frame(lua_state, 30.0);
        FT_MOTION_RATE(agent, 1.485);
        frame(lua_state, 50.0);
        FT_MOTION_RATE(agent, 1.292);
    }
}

unsafe extern "C" fn effect_speciallwhit_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_EDGE_STATUS_SPECIAL_LW_FLAG_IS_HIT_SHIELD) {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 11, -6, 0, 180, 0, 1.2, true);
        }
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield"), true, true);
    }
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success1"), Hash40::new("top"), 0, 21.4, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success2"), Hash40::new("top"), 0, 18.1, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success3"), Hash40::new("top"), 0, 14.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success4"), Hash40::new("top"), 0, 11.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success5"), Hash40::new("top"), 0, 8, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success6"), Hash40::new("top"), 0, 4.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success7"), Hash40::new("top"), 0, 1.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success"), Hash40::new("top"), 0, 13, 9, 0, -55, 0, 0.85, false);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success1"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success2"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success3"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success4"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success5"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success6"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success7"), false, false);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end_l"), Hash40::new("top"), 0, 21.4, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end1_l"), Hash40::new("top"), 0, 18.1, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end2_l"), Hash40::new("top"), 0, 14.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end3_l"), Hash40::new("top"), 0, 11.3, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end4_l"), Hash40::new("top"), 0, 8, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end5_l"), Hash40::new("top"), 0, 4.7, 9, 0, -55, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end6_l"), Hash40::new("top"), 0, 1.3, 9, 0, -55, 0, 0.85, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success1"), Hash40::new("top"), 0, 21.4, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success2"), Hash40::new("top"), 0, 18.1, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success3"), Hash40::new("top"), 0, 14.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success4"), Hash40::new("top"), 0, 11.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success5"), Hash40::new("top"), 0, 8, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success6"), Hash40::new("top"), 0, 4.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("edge_senkou_shield_success7"), Hash40::new("top"), 0, 1.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success"), Hash40::new("top"), 0, 13, 9, 0, -125, 0, 0.85, false);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success1"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success2"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success3"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success4"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success5"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success6"), false, false);
            EFFECT_OFF_KIND(agent, Hash40::new("edge_senkou_shield_success7"), false, false);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end"), Hash40::new("top"), 0, 21.4, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end1"), Hash40::new("top"), 0, 18.1, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end2"), Hash40::new("top"), 0, 14.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end3"), Hash40::new("top"), 0, 11.3, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end4"), Hash40::new("top"), 0, 8, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end5"), Hash40::new("top"), 0, 4.7, 9, 0, -125, 0, 0.85, true);
            EFFECT_FOLLOW(agent, Hash40::new("edge_senkou_shield_success_end6"), Hash40::new("top"), 0, 1.3, 9, 0, -125, 0, 0.85, true);
        }
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3, 4 => game_speciallw_c4, 5 => game_speciallw_c5, 6 => game_speciallw_c6, 7 => game_speciallw_c7, 8 => game_speciallw_c8, 9 => game_speciallw_c9);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3, 4 => effect_speciallw_c4, 5 => effect_speciallw_c5, 6 => effect_speciallw_c6, 7 => effect_speciallw_c7, 8 => effect_speciallw_c8, 9 => effect_speciallw_c9);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => sound_speciallw_c2, 4 => sound_speciallw_c4);
    config::custom_acmd!(agent, Special::Down, "game_speciallwhit", 2 => game_speciallwhit_c2, 3 => game_speciallwhit_c3, 4 => game_speciallwhit_c4, 5 => game_speciallwhit_c5, 6 => game_speciallwhit_c6, 7 => game_speciallwhit_c7, 8 => game_speciallwhit_c8, 9 => game_speciallwhit_c9);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_specialairlw_c2, 3 => game_speciallw_c3, 4 => game_speciallw_c4, 5 => game_speciallw_c5, 6 => game_speciallw_c6, 7 => game_speciallw_c7, 8 => game_speciallw_c8, 9 => game_speciallw_c9);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3, 4 => effect_speciallw_c4, 5 => effect_speciallw_c5, 6 => effect_speciallw_c6, 7 => effect_speciallw_c7, 8 => effect_speciallw_c8, 9 => effect_speciallw_c9);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => sound_speciallw_c2, 4 => sound_speciallw_c4);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwhit", 2 => game_speciallwhit_c2, 3 => game_speciallwhit_c3, 4 => game_speciallwhit_c4, 5 => game_speciallwhit_c5, 6 => game_speciallwhit_c6, 7 => game_specialairlwhit_c7, 8 => game_speciallwhit_c8, 9 => game_speciallwhit_c9);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhit", 2 => acmd_stub, 7 => effect_speciallwhit_c7, 9 => effect_speciallwhit_c9);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhit", 2 => acmd_stub, 7 => effect_speciallwhit_c7, 9 => effect_speciallwhit_c9);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwhit", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwhit", 2 => acmd_stub);
}
