use super::*;
use config::Special;

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_SEARCH);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_INT_TAKEOUT_REQUEST);
    }
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_SEARCH);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_INT_TAKEOUT_REQUEST);
    }
}

unsafe extern "C" fn effect_specialn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("shizue_putaway_catch"), Hash40::new("top"), 0, 8, 23, 0, 0, 0, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.95);
    }
}

unsafe extern "C" fn effect_specialairn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("shizue_putaway_catch"), Hash40::new("top"), 0, 8, 23, 0, 0, 0, 1.6, true);
    }
}

unsafe extern "C" fn game_specialnfailure_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 35, 8, 0, 90, 4.0, 0.0, 7.5, 10.0, Some(0.0), Some(7.5), Some(14.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfailure_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnfailure_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("shizue_putaway_catch"), Hash40::new("top"), 0, 8, 12, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.157, 0.902);
        LAST_EFFECT_SET_RATE(agent, -1.0);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("shizue_putaway_falsh"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("shizue_putaway_catch"), true, true);
    }
}

unsafe extern "C" fn game_specialnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.8);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialntake_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
}

unsafe extern "C" fn game_specialnuse_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, Hash40::new("hi"), false, -1.0);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_HI_FLAG_START);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 40, 0, 100, 7.5, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SHIZUE_INSTANCE_WORK_ID_FLAG_ADJUST_ANGLE);
    }
}

unsafe extern "C" fn game_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, Hash40::new("air_hi"), false, -1.0);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_HI_FLAG_START);
        WorkModule::on_flag(boma, *FIGHTER_SHIZUE_INSTANCE_WORK_ID_FLAG_ADJUST_ANGLE);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 40, 0, 100, 7.5, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specialairhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, Hash40::new("air_end"), false, -1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 40, 0, 100, 7.5, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 0.3);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 60, 40, 0, 100, 6.0, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_specialairhilanding_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_SHIZUE_GENERATE_ARTICLE_SWING, Hash40::new("air_landing"), false, -1.0);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 3 => effect_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 3 => effect_specialairn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfailure", 2 => game_specialnfailure_c2, 3 => game_specialnfailure_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfailure", 2 => game_specialnfailure_c2, 3 => game_specialnfailure_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnfailure", 2 => effect_specialnfailure_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnfailure", 2 => effect_specialnfailure_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfire", 3 => game_specialnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfire", 3 => game_specialnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialntake", 3 => game_specialntake_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairntake", 3 => game_specialntake_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnuse", 3 => game_specialnuse_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnuse", 3 => game_specialnuse_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 3 => game_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 3 => game_specialairhiend_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 3 => effect_specialhi_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhilanding1", 2 => game_specialairhilanding_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhilanding2", 2 => game_specialairhilanding_c2);
}