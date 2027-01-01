use super::*;
use config::Special;

unsafe extern "C" fn effect_specialnhold_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("pacman_fruit_change"), Hash40::new("top"), -1, 21, 8.25, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.682, 0.867);
    }
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -2, 0, 0, 0, 1, 2, 0, 4, 0, 0, 0, true);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specialnhold_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("pacman_fruit_change"), Hash40::new("top"), -1, 21, 8.25, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.494, 1.0, 0.612);
    }
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -2, 0, 0, 0, 1, 2, 0, 4, 0, 0, 0, true);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specialairnhold_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("pacman_fruit_change"), Hash40::new("top"), -1, 21, 8.25, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.682, 0.867);
    }
}

unsafe extern "C" fn effect_specialairnhold_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("pacman_fruit_change"), Hash40::new("top"), -1, 21, 8.25, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.494, 1.0, 0.612);
    }
}

unsafe fn pellet_vortex(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_ESA) {
        let pellet = lua_bind::Article::get_battle_object_id(ArticleModule::get_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_ESA)) as u32;
        if sv_battle_object::is_active(pellet) {
            let pellet = sv_battle_object::module_accessor(pellet);
            let vortex = EffectModule::req_follow(pellet, Hash40::new("pacman_esa_vortex"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.8, true, 0, 0, 0, 0, 0, false, false) as u32;
            EffectModule::set_rate(pellet, vortex, 1.5);
        }
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_ESA, false, -1);
    }
}

unsafe extern "C" fn game_specialsreturn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn sound_specialsloop_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    loop {
        frame(lua_state, 7.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s01"));
        }
        wait(lua_state, 6.0);
    }
}

unsafe extern "C" fn sound_specialsloop_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s01"));
        }
        wait(lua_state, 27.0);
    }
}

unsafe extern "C" fn game_specialairsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_ESA, false, -1);
    }
}

unsafe extern "C" fn game_specialairsreturn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn sound_specialairsloop_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    loop {
        frame(lua_state, 7.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s01"));
        }
        wait(lua_state, 6.0);
    }
}

unsafe extern "C" fn sound_specialairsloop_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s01"));
        }
        wait(lua_state, 27.0);
    }
}

unsafe extern "C" fn effect_specialsloop_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            pellet_vortex(agent);
        }
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 10, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 10, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 10, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialairsloop_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            pellet_vortex(agent);
        }
        wait(lua_state, 15.0);
    }
}

unsafe extern "C" fn game_specialsmove_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 10.0, 70, 90, 0, 30, 5.0, 0.0, 2.5, 0.0, None, None, None, 0.8, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 12, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specialsmove_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 10.0, 45, 90, 0, 30, 5.0, 0.0, 2.5, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn effect_specialsmove_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pacman_power_wind"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, false);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    loop {
        if is_excute(agent) {
            pellet_vortex(agent);
        }
        wait(lua_state, 15.0);
    }
}

unsafe extern "C" fn sound_specialsmove_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s01"));
        PLAY_SE(agent, Hash40::new("se_pacman_special_s02"));
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s03"));
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s02"));
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s03"));
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s03"));
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pacman_special_s02"));
    }
}

unsafe extern "C" fn sound_specialsmove_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    loop {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s02"));
        }
        wait(lua_state, 10.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_pacman_special_s03"));
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_specialsdash_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *FIGHTER_PACMAN_STATUS_SPECIAL_S_WORK_FLAG_EAT_POWER_ESA) {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 1.0, 50, 108, 0, 50, 6.0, 0.0, 2.8, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 1.0, 361, 40, 0, 40, 6.0, 0.0, 2.8, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        }
    }
}

unsafe extern "C" fn game_specialsdash_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *FIGHTER_PACMAN_STATUS_SPECIAL_S_WORK_FLAG_EAT_POWER_ESA) {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 1.0, 50, 110, 0, 60, 6.0, 0.0, 2.8, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 1.0, 361, 50, 0, 40, 6.0, 0.0, 2.8, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        }
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !WorkModule::is_flag(boma, *FIGHTER_PACMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_TRAMPOLINE_JUMP) {
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, false, -1);
        }
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 5.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 0.2);
    }
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 1.0);
    }
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !WorkModule::is_flag(boma, *FIGHTER_PACMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_TRAMPOLINE_JUMP) {
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, false, -1);
        }
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 0.5);
    }
}

unsafe extern "C" fn game_specialairhistart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !WorkModule::is_flag(boma, *FIGHTER_PACMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_TRAMPOLINE_JUMP) {
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, false, -1);
        }
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 5.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 0.2);
    }
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 1.0);
    }
}

unsafe extern "C" fn game_specialairhistart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !WorkModule::is_flag(boma, *FIGHTER_PACMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_TRAMPOLINE_JUMP) {
        if is_excute(agent) {
            ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, false, -1);
        }
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    if ArticleModule::is_exist(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE) {
        ArticleModule::set_rate(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_TRAMPOLINE, 0.5);
    }
}

unsafe extern "C" fn effect_specialhistart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pacman_change_start"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialairhiloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.5, 105, 130, 100, 0, 7.0, 0.0, 8.0, -3.0, Some(0.0), Some(8.0), Some(3.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 1.5, 90, 130, 100, 0, 7.0, 0.0, 10.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 80, 115, 0, 81, 9.4, 0.0, 9.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairhiloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 2.14, 92, 78, 0, 41, 5.0, -0.5, 2.0, 0.0, Some(0.5), Some(2.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 3.0, 86, 95, 0, 40, 4.4, -0.5, 2.0, 0.0, Some(0.5), Some(2.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("pizzapacman"), 4.2, 60, 108, 0, 40, 3.8, -0.5, 2.0, 0.0, Some(0.5), Some(2.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairhiloop_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 15, 0, 90, 0, 0, 0.85, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.7);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pacman_pacnjump"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PACMAN_GENERATE_ARTICLE_FIREHYDRANT, false, -1);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwfailure_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhold", 2 => effect_specialnhold_c2, 3 => effect_specialnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnhold", 2 => effect_specialairnhold_c2, 3 => effect_specialairnhold_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsreturn", 3 => game_specialsreturn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specialsloop", 2 => sound_specialsloop_c2, 3 => sound_specialsloop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialairsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsreturn", 3 => game_specialairsreturn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsloop", 2 => sound_specialairsloop_c2, 3 => sound_specialairsloop_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsloop", 3 => effect_specialsloop_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsloop", 3 => effect_specialairsloop_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsmove", 2 => game_specialsmove_c2, 3 => game_specialsmove_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsmove", 3 => effect_specialsmove_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialsmove", 2 => sound_specialsmove_c2, 3 => sound_specialsmove_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsdash", 2 => game_specialsdash_c2, 3 => game_specialsdash_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialairhistart_c2, 3 => game_specialairhistart_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 2 => effect_specialhistart_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiloop", 2 => game_specialairhiloop_c2, 3 => game_specialairhiloop_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhiloop", 2 => effect_specialairhiloop_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiloop", 2 => effect_specialairhiloop_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwfailure", 3 => game_speciallwfailure_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwfailure", 3 => game_speciallwfailure_c3, _ => acmd_stub);
}
