use super::*;
use config::Special;

unsafe extern "C" fn game_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.67);
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.5);
}

unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.7);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_SHOOT);
        KineticModule::clear_speed_all(boma);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_SHOOT);
        KineticModule::clear_speed_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.0, 1.2);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_FAIL) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("koopajr_cannon_miss"), Hash40::new("clowntongue2"), 3, 0, 0, 0, 0, -90, 0.5, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, false);
            LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FLIP(agent, Hash40::new("koopajr_zibaku_start_l"), Hash40::new("koopajr_zibaku_start_r"), Hash40::new("top"), 0, 7, 9, 90, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, true, *EF_FLIP_NONE);
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_cannon_shot_r"), Hash40::new("koopajr_cannon_shot_l"), Hash40::new("top"), 0, 7, 8, 90, 0, 0, 0.35, true, *EF_FLIP_NONE);
            EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, false);
            LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_FAIL) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("koopajr_cannon_miss"), Hash40::new("clowntongue2"), 3, 0, 0, 0, 0, -90, 0.5, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
            LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_cannon_shot_r"), Hash40::new("koopajr_cannon_shot_l"), Hash40::new("top"), 0, 7, 8, 90, 0, 0, 0.5, true, *EF_FLIP_NONE);
            EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 7, 12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 9, 13, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
            LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_FAIL) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("koopajr_cannon_miss"), Hash40::new("clowntongue2"), 3, 0, 0, 0, 0, -90, 0.5, 0, 0, 0, 0, 0, 0, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FLIP(agent, Hash40::new("koopajr_zibaku_start_l"), Hash40::new("koopajr_zibaku_start_r"), Hash40::new("top"), 0, 9, 9, 90, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, true, *EF_FLIP_NONE);
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_cannon_shot_r"), Hash40::new("koopajr_cannon_shot_l"), Hash40::new("top"), 0, 9, 8, 90, 0, 0, 0.35, true, *EF_FLIP_NONE);
        }
    }
}

unsafe extern "C" fn effect_specialairnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_N_FLAG_FAIL) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("koopajr_cannon_miss"), Hash40::new("clowntongue2"), 3, 0, 0, 0, 0, -90, 0.5, 0, 0, 0, 0, 0, 0, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_cannon_shot_r"), Hash40::new("koopajr_cannon_shot_l"), Hash40::new("top"), 0, 9, 8, 90, 0, 0, 0.5, true, *EF_FLIP_NONE);
            EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 7, 12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 9, 13, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        }
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("clownhip"), 2.0, 45, 58, 0, 80, 3.6, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("clownhip"), 2.0, 45, 58, 0, 80, 1.5, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("clownhip"), 8.0, 80, 89, 0, 61, 3.6, 0.0, 1.5, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("clownhip"), 8.0, 55, 89, 0, 61, 4.0, 0.0, 3.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("clownhip"), 1.0, 20, 46, 0, 91, 3.6, 0.0, 1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("clownhip"), 1.0, 20, 46, 0, 91, 1.5, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("clownhip"), 4.0, 55, 133, 0, 64, 3.6, 0.0, 1.5, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("clownhip"), 4.0, 30, 133, 0, 64, 4.0, 0.0, 3.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 30, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_specialsspin_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ADD_SPEED_NO_LIMIT(agent, 1.0, 0.0);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ATTACK(agent, 0, 0, Hash40::new("throw"), 1.25, 20, 100, 65, 0, 5.8, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-7.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 42.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 2, 1, Hash40::new("throw"), 2.5, 45, 42, 0, 94, 10.4, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-7.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 43.0);
    FT_MOTION_RATE(agent, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.25);
    }
    frame(lua_state, 46.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.5);
    }
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn game_specialsspin_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ATTACK(agent, 0, 0, Hash40::new("throw"), 0.0, 45, 80, 0, 60, 5.2, 0.0, 6.0, 6.0, Some(0.0), Some(6.0), Some(-7.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 30, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.52632);
    }
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn game_specialairsspin_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ADD_SPEED_NO_LIMIT(agent, 1.0, 0.0);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ATTACK(agent, 0, 0, Hash40::new("throw"), 1.0, 20, 100, 65, 0, 5.8, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-7.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 42.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 2, 1, Hash40::new("throw"), 2.0, 45, 23, 0, 104, 10.4, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-7.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 43.0);
    FT_MOTION_RATE(agent, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.25);
    }
    frame(lua_state, 46.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.5);
    }
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn game_specialairsspin_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_SPIN_TURN_JUMP);
        ATTACK(agent, 0, 0, Hash40::new("throw"), 0.0, 45, 80, 0, 60, 5.2, 0.0, 6.0, 6.0, Some(0.0), Some(6.0), Some(-7.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 30, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KOOPAJR_STATUS_SPECIAL_S_FLAG_NORMAL_GRAVITY);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.52632);
    }
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        KineticModule::clear_speed_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 15.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.06667);
    }
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, -1.5, 0.0);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn game_specialairsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 15.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 0.06667);
    }
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, -1.5, 0.0);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART) {
        ArticleModule::set_rate(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_KART, 1.0);
    }
}

unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 10.0);
    loop {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
            FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 5, 0, -8, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
            FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 5, 0, 8, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialsspin_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if smash::app::sv_animcmd::get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 22, 0, 0, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        frame(lua_state, 10.0);
        for _ in 0..5 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
                LAST_EFFECT_SET_RATE(agent, 1.4);
            }
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("koopajr_kart_spark"), Hash40::new("top"), 0, 0, 7, 0, 180, 0, 1.5, true);
            }
            wait(lua_state, 7.0);
        }
    } else {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 22, 0, 0, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        frame(lua_state, 10.0);
        for _ in 0..5 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
                LAST_EFFECT_SET_RATE(agent, 1.4);
            }
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("koopajr_kart_spark"), Hash40::new("top"), 0, 0, 7, 0, 180, 0, 1.5, true);
            }
            wait(lua_state, 7.0);
        }
    }
}

unsafe extern "C" fn effect_specialairsspin_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if smash::app::sv_animcmd::get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        frame(lua_state, 10.0);
        for _ in 0..4 {
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.1, true);
                EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 8, 0, 0, 180, 0, 1.1, true);
            }
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("koopajr_kart_spark"), Hash40::new("top"), 0, 0, 7, 0, 180, 0, 1.5, true);
            }
            wait(lua_state, 10.0);
        }
    } else {
        frame(lua_state, 10.0);
        for _ in 0..4 {
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 5, 0, 180, 0, 0, 1.1, true);
                EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 8, 0, 180, 180, 0, 1.1, true);
            }
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("koopajr_kart_spark"), Hash40::new("top"), 0, 0, 7, 0, 180, 0, 1.5, true);
            }
            wait(lua_state, 10.0);
        }
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("koopajr_dash_red"), Hash40::new("top"), 0, 7, -3, 90, 0, 0, 1.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire_fly"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.8, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 5, 0, -8, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("koopajr_dash_red"), Hash40::new("top"), 0, 7, -3, 90, 0, 0, 1.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire_fly"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.8, true);
    }
}

unsafe extern "C" fn sound_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_s"));
        PLAY_SEQUENCE(agent, Hash40::new("seq_koopajr_rnd_special_s"));
    }
}

unsafe extern "C" fn sound_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_s"));
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.75);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.33333);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 0.7);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialairhistart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.75);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 0.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.33333);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 0.7);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.88888);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        SA_SET(agent, *SITUATION_KIND_AIR);
        SET_SPEED_EX(agent, 0.0, 4.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 8.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 1.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.88888);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 0.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        SA_SET(agent, *SITUATION_KIND_AIR);
        SET_SPEED_EX(agent, 0.0, 4.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 8.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 1.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhijrrise_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.019);
}

unsafe extern "C" fn game_specialhijrattack_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_HAMMER, false, -1);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 361, 90, 0, 50, 7.0, 0.0, 8.0, -12.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 361, 90, 0, 50, 3.5, 0.0, 8.0, -10.0, Some(0.0), Some(8.0), Some(-3.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.66666);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 361, 90, 0, 50, 7.0, 0.0, 8.0, 12.5, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 361, 90, 0, 50, 3.5, 0.0, 8.0, 10.0, Some(0.0), Some(8.0), Some(3.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        ArticleModule::remove(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
}

unsafe extern "C" fn game_specialhijrattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_HAMMER, false, -1);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 361, 90, 0, 50, 7.0, 0.0, 8.0, -12.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 361, 90, 0, 50, 3.5, 0.0, 8.0, -10.0, Some(0.0), Some(8.0), Some(-3.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.66666);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 361, 90, 0, 50, 7.0, 0.0, 8.0, 12.5, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 361, 90, 0, 50, 3.5, 0.0, 8.0, 10.0, Some(0.0), Some(8.0), Some(3.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        ArticleModule::remove(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
}

unsafe extern "C" fn game_specialhijrfall_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 17.0, 75, 50, 0, 85, 7.0, 0.0, 4.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_specialhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_zibaku_start_l"), Hash40::new("koopajr_zibaku_start_r"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 0.6, true, *EF_FLIP_NONE);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FLW_POS(agent, Hash40::new("koopajr_zibaku_black_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_specialairhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("koopajr_zibaku_start_l"), Hash40::new("koopajr_zibaku_start_r"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 0.6, true, *EF_FLIP_NONE);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("koopajr_zibaku_black_smoke"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn sound_specialairhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_koopajr_special_h01"));
    }
}

unsafe extern "C" fn sound_specialhijrrise_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SEQUENCE(agent, Hash40::new("seq_koopajr_rnd_special_h"));
        PLAY_SE(agent, Hash40::new("se_koopajr_special_h02"));
    }
}

unsafe extern "C" fn effect_specialhijrfall_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("koopajr_zibaku_line"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, true);
        EFFECT_FOLLOW(agent, Hash40::new("koopajr_dive_line"), Hash40::new("top"), 0, 12, 0, -90, 0, 0, 0.8, true);
    }
}

unsafe extern "C" fn sound_specialhijrfall_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_swing_08"));
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_MECHAKOOPA, false, -1);
    }
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_KOOPAJR_GENERATE_ARTICLE_MECHAKOOPA, false, -1);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 5, 12, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 5, 12, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 14, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialnshoot_c2, 3 => game_specialairnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshoot", 2 => effect_specialnshoot_c2, 3 => effect_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshoot", 2 => effect_specialairnshoot_c2, 3 => effect_specialairnshoot_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsspin", 2 => game_specialsspin_c2, 3 => game_specialsspin_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsspin", 2 => game_specialairsspin_c2, 3 => game_specialairsspin_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialairsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 3 => effect_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsspin", 2 => effect_specialsspin_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsspin", 2 => effect_specialairsspin_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 3 => effect_specialairs_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 3 => sound_specials_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialairs", 3 => sound_specialairs_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialairhistart_c2, 3 => game_specialairhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhijrrise", 3 => game_specialhijrrise_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhijrattack", 2 => game_specialhijrattack_c2, 3 => game_specialhijrattack_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhijrfall", 3 => game_specialhijrfall_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 3 => effect_specialhistart_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhistart", 3 => effect_specialairhistart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhistart", 3 => sound_specialairhistart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialhistart", 3 => sound_specialairhistart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialhijrrise", 3 => sound_specialhijrrise_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhijrfall", 3 => effect_specialhijrfall_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialhijrfall", 3 => sound_specialhijrfall_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3, _ => acmd_stub);
}
