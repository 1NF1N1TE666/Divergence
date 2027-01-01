use super::*;
use config::Special;

unsafe extern "C" fn game_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, false, -1);
    }
}

unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.4);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.583);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.417);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, false, -1);
    }
}

unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 0.875);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX);
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, if full { 1.5 } else { 1.583 });
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnshoot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX);
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, if full { 1.583 } else { 1.458 });
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.071);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, false, -1);
    }
}

unsafe extern "C" fn game_specialnshoot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX);
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, if full { 0.6 } else { 1.6 });
    frame(lua_state, 6.0);
    if is_excute(agent) {
        let charge = WorkModule::get_float(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLOAT_CHARGE_RATE).clamp(0.0, 1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0 + 12.0 * charge, (40.0 - 1.0 * charge) as u64, (26.0 + 46.0 * charge) as i32, 0, (48.0 + 19.0 * charge) as i32, 2.316 + 2.964 * charge, 0.0, 5.3, 6.3, Some(0.0), Some(5.3), Some(14.3 + 10.0 * charge), 1.0 + 2.1 * charge, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, (-0.6 - 3.4 * charge) as i32, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, if full { 1.833 } else { 1.611 });
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        let charge = WorkModule::get_float(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLOAT_CHARGE_RATE).clamp(0.0, 1.0);
        EFFECT(agent, Hash40::new("mewtwo_shadowball_bomb"), Hash40::new("top"), 0, 5.3, 6.3, 0, 0, 0, 0.5 + 0.6 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_speedbooster"), Hash40::new("top"), 0, 5.3, 10.3 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_speedbooster"), false, true);
    }
}

unsafe extern "C" fn game_specialairnshoot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX);
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, if full { 0.6 } else { 1.6 });
    frame(lua_state, 6.0);
    if is_excute(agent) {
        let charge = WorkModule::get_float(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLOAT_CHARGE_RATE).clamp(0.0, 1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0 + 12.0 * charge, (40.0 - 1.0 * charge) as u64, (26.0 + 46.0 * charge) as i32, 0, (48.0 + 19.0 * charge) as i32, 2.316 + 2.964 * charge, 0.0, 5.0, 6.3, Some(0.0), Some(5.0), Some(14.3 + 10.0 * charge), 1.0 + 2.1 * charge, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, (-0.6 - 3.4 * charge) as i32, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, if full { 2.167 } else { 1.556 });
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairnshoot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        let charge = WorkModule::get_float(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLOAT_CHARGE_RATE).clamp(0.0, 1.0);
        EFFECT(agent, Hash40::new("mewtwo_shadowball_bomb"), Hash40::new("top"), 0, 5.0, 6.3, 0, 0, 0, 0.5 + 0.6 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_speedbooster"), Hash40::new("top"), 0, 5.0, 10.3 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_speedbooster"), false, true);
    }
}

unsafe extern "C" fn game_specialnstart_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.111);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, false, -1);
    }
}

unsafe extern "C" fn game_specialnshoot_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.167);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 5.3, 6.3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnshoot_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 5.0, 6.3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        }
    }
}

unsafe extern "C" fn game_specialnstart_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.167);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, false, -1);
    }
}

unsafe extern "C" fn game_specialnshoot_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        CORRECT(agent, *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_MEWTWO_GENERATE_ARTICLE_SHADOWBALL, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    }
    FT_MOTION_RATE(agent, 1.167);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5.3, 6.3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnshoot_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("mewtwo_shadowball_max_hand"), false, false);
    }
    frame(lua_state, 6.0);
    if WorkModule::is_flag(boma, *FIGHTER_MEWTWO_SPECIAL_N_STATUS_WORK_ID_FLAG_CHARGE_MAX) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5.0, 6.3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        }
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3, 5 => game_specialnstart_c5, 6 => game_specialnstart_c6, 7 => game_specialnstart_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3, 5 => game_specialnstart_c5, 6 => game_specialnstart_c6, 7 => game_specialnstart_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3, 4 => game_specialnshoot_c4, 5 => game_specialnshoot_c5, 6 => game_specialnshoot_c6, 7 => game_specialnshoot_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialairnshoot_c2, 3 => game_specialnshoot_c3, 4 => game_specialairnshoot_c4, 5 => game_specialairnshoot_c5, 6 => game_specialnshoot_c6, 7 => game_specialnshoot_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshoot", 5 => effect_specialnshoot_c5, 6 => effect_specialnshoot_c6, 7 => effect_specialnshoot_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshoot", 5 => effect_specialairnshoot_c5, 6 => effect_specialairnshoot_c6, 7 => effect_specialairnshoot_c7);
}
