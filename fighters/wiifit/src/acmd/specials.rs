use super::*;
use config::Special;

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnhold_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 2.2);
    }
}

unsafe extern "C" fn game_specialnhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.3);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 4.0, 2.2);
    }
}

unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_WIIFIT_GENERATE_ARTICLE_SUNBULLET, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_WIIFIT_GENERATE_ARTICLE_SUNBULLET, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshootmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 9, 9, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnshootmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 9, 9, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialnshootmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 9, 9, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnshootmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 9, 9, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialsjump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_jump_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_WIIFIT_GENERATE_ARTICLE_HULAHOOP, false, -1);
    }
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_WIIFIT_GENERATE_ARTICLE_HULAHOOP, false, -1);
    }
}

unsafe extern "C" fn game_specialhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_WIIFIT_GENERATE_ARTICLE_HULAHOOP, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
    }
}

unsafe extern "C" fn game_specialhijump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.66666);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.64935);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 367, 80, 40, 0, 12.0, 0.0, 10.0, 11.0, Some(0.0), Some(10.0), Some(-11.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 4, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 77.0);
    FT_MOTION_RATE(agent, 0.65);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhijump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_jump_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 2.3, 2, 2, 2, 20, 180, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 2, 2, 2, 2, 20, 180, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 18, 0, 0, 180, 0, 2, 2, 2, 2, 20, 180, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
    }
    wait(lua_state, 3.0);
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 1.9, 2, 2, 2, 20, 180, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.6, 2, 2, 2, 20, 180, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 18, 0, 0, 180, 0, 1.6, 2, 2, 2, 20, 180, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
        }
        wait(lua_state, 3.0);
        wait(lua_state, 7.0);
    }
}

unsafe extern "C" fn game_speciallwstartl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwfailurel_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwsuccessl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 60, 65, 0, 90, 20.0, 0.0, 12.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 8.0, 361, 55, 0, 55, 48.0, 0.0, 12.0, 5.0, None, None, None, 1.0, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 29.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwsuccessl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.7);
}

unsafe extern "C" fn effect_speciallws_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1.0, 0.0, 0.0, 0.0);
        FLASH_FRM(agent, 100, 1.0, 0.078, 0.0, 0.51);
    }
    wait(lua_state, 100.0);
    if is_excute(agent) {
        FLASH(agent, 1.0, 0.078, 0.0, 0.51);
    }
}

unsafe extern "C" fn effect_speciallwsuccessl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FLASH(agent, 1.0, 0.039, 0.0, 0.392);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 0.706, 0.706, 0.706, 0.51);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1.0, 0.039, 0.0, 0.392);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 0.706, 0.706, 0.706, 0.51);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_status_up"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_speciallwsuccessl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hit_aura"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.4);
        EFFECT_FOLLOW(agent, Hash40::new("sys_recovery"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 0.0, 1.0, 1.0, 0.392);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_speciallwsuccessl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("vc_wiifit_special_l01"));
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_wiifit_special_l02"));
        PLAY_SE(agent, Hash40::new("se_wiifit_special_l02"));
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
    }
}

unsafe extern "C" fn expression_speciallwsuccessl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        ItemModule::set_have_item_visibility(boma, false, 0);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_beams"), 0, false, 0x50000000);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnhold", 2 => game_specialnhold_c2, 3 => game_specialnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnhold", 2 => game_specialnhold_c2, 3 => game_specialnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshootmax", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshootmax", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshootmax", 2 => effect_specialnshootmax_c2, 3 => effect_specialnshootmax_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshootmax", 2 => effect_specialairnshootmax_c2, 3 => effect_specialairnshootmax_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsjump", 3 => effect_specialsjump_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhiend", 3 => game_specialhiend_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhijump", 3 => game_specialhijump_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhijump", 3 => effect_specialhijump_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwstartl", 3 => game_speciallwstartl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwstartl", 3 => game_speciallwstartl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallwstartr", 3 => game_speciallwstartl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwstartr", 3 => game_speciallwstartl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallwfailurel", 2 => game_speciallwfailurel_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwfailurel", 2 => game_speciallwfailurel_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallwfailurer", 2 => game_speciallwfailurel_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwfailurer", 2 => game_speciallwfailurel_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallwsuccessl", 2 => game_speciallwsuccessl_c2, 3 => game_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwsuccessl", 2 => game_speciallwsuccessl_c2, 3 => game_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallwsuccessr", 2 => game_speciallwsuccessl_c2, 3 => game_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwsuccessr", 2 => game_speciallwsuccessl_c2, 3 => game_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallws", 2 => effect_speciallws_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlws", 2 => effect_speciallws_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwsuccessl", 2 => effect_speciallwsuccessl_c2, 3 => effect_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwsuccessl", 2 => effect_speciallwsuccessl_c2, 3 => effect_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwsuccessr", 2 => effect_speciallwsuccessl_c2, 3 => effect_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwsuccessr", 2 => effect_speciallwsuccessl_c2, 3 => effect_speciallwsuccessl_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwsuccessl", 2 => sound_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwsuccessl", 2 => sound_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwsuccessr", 2 => sound_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwsuccessr", 2 => sound_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "expression_speciallwsuccessl", 2 => expression_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlwsuccessl", 2 => expression_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "expression_speciallwsuccessr", 2 => expression_speciallwsuccessl_c2);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlwsuccessr", 2 => expression_speciallwsuccessl_c2);
}
