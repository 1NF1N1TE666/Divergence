// Robin's specials: ACMD scripts for the Sm4sh customs.

use super::*;
use config::Special;

// Thunder+, casting: slower.
unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_N_SHOOT_FLAG_TRY);
    }
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.53333);
    frame(agent.lua_state_agent, 27.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Speed Thunder, casting: faster.
unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_N_SHOOT_FLAG_TRY);
    }
    frame(agent.lua_state_agent, 31.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Thunder+, charging: rings of dust that speed up.
unsafe extern "C" fn effect_specialnhold_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    for _ in 0..4 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.65, 0, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 18.0);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.65, 0, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 12.0);
    }
    loop {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.65, 0, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 10.0);
    }
}

// Speed Thunder, charging: quick dust.
unsafe extern "C" fn effect_specialnhold_c3(agent: &mut L2CAgentBase) {
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 15, 0, 4, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 1.5);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

// Speed Thunder, starting: flash.
unsafe extern "C" fn effect_specialnstart_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("arml"), 2, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
}

// Thunder+, starting Thoron: slower.
unsafe extern "C" fn game_specialntronstart_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 2.4);
    frame(agent.lua_state_agent, 6.0);
    FT_MOTION_RATE(agent, 1.07692);
    frame(agent.lua_state_agent, 19.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Speed Thunder, starting Thoron: faster.
unsafe extern "C" fn game_specialntronstart_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.94444);
    frame(agent.lua_state_agent, 19.0);
    FT_MOTION_RATE(agent, 0.8);
}

// Thunder+, ending Thoron: slower.
unsafe extern "C" fn game_specialntronend_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 28.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Arcfire+, casting: slower.
unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 8.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_S_FLAG_TRY);
    }
    frame(agent.lua_state_agent, 35.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 40.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Fire Wall, casting: faster.
unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(agent.lua_state_agent, 6.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(agent.lua_state_agent, 16.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_S_FLAG_TRY);
    }
}

// Fire Wall, casting in the air: faster, drift held down.
unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 0.8, 0.0);
    }
    frame(agent.lua_state_agent, 6.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(agent.lua_state_agent, 16.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_S_FLAG_TRY);
    }
}

// Arcfire+, casting: no voice.
unsafe extern "C" fn sound_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    if WorkModule::is_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_S_FLAG_SHOOT_OK) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_reflet_special_s01"));
        }
    }
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_S_FLAG_SHOOT_OK) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_reflet_mp_empty"));
            PLAY_SEQUENCE(agent, Hash40::new("seq_reflet_rnd_special_empty"));
        }
    }
}

// Soaring Elwind, first blade.
unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_REFLET_GENERATE_ARTICLE_ELWIND, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_HI_FLAG_JUMP);
    }
    frame(agent.lua_state_agent, 10.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 15.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_HI_FLAG_TRY_2ND);
    }
}

// Gliding Elwind, first blade.
unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 3.0);
    FT_MOTION_RATE(agent, 1.4);
    frame(agent.lua_state_agent, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_REFLET_GENERATE_ARTICLE_ELWIND, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_HI_FLAG_JUMP);
    }
    frame(agent.lua_state_agent, 9.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_HI_FLAG_TRY_2ND);
    }
}

// Gliding Elwind, first blade: sounds.
unsafe extern "C" fn sound_specialhi_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        PLAY_SEQUENCE(agent, Hash40::new("seq_reflet_rnd_special_h"));
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_reflet_special_h02"));
    }
}

// Soaring Elwind, second blade.
unsafe extern "C" fn game_specialhi2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 13.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_REFLET_GENERATE_ARTICLE_ELWIND, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_HI_FLAG_JUMP);
    }
}

// Soaring Elwind, second blade: effects.
unsafe extern "C" fn effect_specialhi2_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("reflet_elwind_start"), Hash40::new("handr"), 1, 1, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("sys_flash"), Hash40::new("havel"), -1, 0, 0, 0, 0, 0, 0.45, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    frame(agent.lua_state_agent, 20.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, -20, 1, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 24.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 28.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 32.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 36.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

// Soaring Elwind, second blade in the air: effects.
unsafe extern "C" fn effect_specialairhi2_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("reflet_elwind_start"), Hash40::new("handr"), 1, 1, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("sys_flash"), Hash40::new("havel"), -1, 0, 0, 0, 0, 0, 0.45, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    frame(agent.lua_state_agent, 20.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 24.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 28.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 32.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, -2, 0, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 1.0, 0.4);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 36.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

// Soaring Elwind, second blade: sounds.
unsafe extern "C" fn sound_specialhi2_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_reflet_special_h01"));
        PLAY_SE(agent, Hash40::new("se_reflet_special_h01"));
    }
}

// Distant Nosferatu, grabbing far away.
unsafe extern "C" fn game_speciallwstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(agent.lua_state_agent, 19.0);
    FT_MOTION_RATE(agent, 6.0);
    if is_excute(agent) {
        KineticModule::clear_speed_all(boma);
    }
    frame(agent.lua_state_agent, 21.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 22.0);
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("top"), 7.5, 0.0, 10.0, 44.0, None, None, None, *FIGHTER_STATUS_KIND_CATCHED_REFLET, *COLLISION_SITUATION_MASK_G);
            CATCH(agent, 1, Hash40::new("top"), 4.7, 0.0, 10.0, 44.0, Some(0.0), Some(10.0), Some(41.2), *FIGHTER_STATUS_KIND_CATCHED_REFLET, *COLLISION_SITUATION_MASK_A);
        }
    }
}

// Goetia, pulling foes in, then grabbing.
unsafe extern "C" fn game_speciallwstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 2.0);
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 367, 80, 0, 20, 20.0, 0.0, 10.0, 18.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_MAGIC);
        }
    }
    frame(agent.lua_state_agent, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 21.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 22.0);
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("top"), 7.0, 0.0, 10.0, 18.0, None, None, None, *FIGHTER_STATUS_KIND_CATCHED_REFLET, *COLLISION_SITUATION_MASK_G);
            CATCH(agent, 1, Hash40::new("top"), 4.2, 0.0, 10.0, 18.0, Some(0.0), Some(10.0), Some(15.2), *FIGHTER_STATUS_KIND_CATCHED_REFLET, *COLLISION_SITUATION_MASK_A);
        }
    }
}

// Distant Nosferatu, casting: effects.
unsafe extern "C" fn effect_speciallwstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        frame(agent.lua_state_agent, 14.0);
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("sys_flash"), Hash40::new("havel"), -1, 1, 0, 0, 0, 0, 0.45, true);
        }
        frame(agent.lua_state_agent, 15.0);
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia"), Hash40::new("top"), 0, 5, 44, 0, 0, 0, 1, true);
        }
    }
}

// Goetia, casting: effects.
unsafe extern "C" fn effect_speciallwstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        frame(agent.lua_state_agent, 11.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("reflet_spin_wind_grey"), Hash40::new("top"), 0, 10, 18.5, 0, 0, 90, 2, true);
            LAST_EFFECT_SET_COLOR(agent, 0.42, 0.2, 1.0);
            LAST_EFFECT_SET_RATE(agent, 1.3);
        }
        frame(agent.lua_state_agent, 14.0);
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("sys_flash"), Hash40::new("havel"), -1, 1, 0, 0, 0, 0, 0.45, true);
        }
        frame(agent.lua_state_agent, 15.0);
        if is_excute(agent) {
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia"), Hash40::new("top"), 0, 0, 18, 0, 0, 0, 2.3, true);
        }
        frame(agent.lua_state_agent, 24.0);
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("reflet_spin_wind_grey"), false, true);
        }
    }
}

// Goetia, casting: no voice.
unsafe extern "C" fn sound_speciallwstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 22.0);
    if !WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_reflet_special_l01"));
        }
    }
    if WorkModule::is_flag(boma, *FIGHTER_REFLET_INSTANCE_WORK_ID_FLAG_SPECIAL_FAILURE) {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_reflet_mp_empty"));
            PLAY_SEQUENCE(agent, Hash40::new("seq_reflet_rnd_special_empty"));
        }
    }
}

// Distant Nosferatu, draining.
unsafe extern "C" fn game_speciallwcapture_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        smash_script::macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 0.0, 60, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
    loop {
        if WorkModule::get_int64(boma, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_WORK_INT_CATCH_STATUS) != *FIGHTER_REFLET_STATUS_SPECIAL_LW_CATCH_STATUS_NONE as u64 {
            wait(agent.lua_state_agent, 6.0);
            if is_excute(agent) {
                ATTACK(agent, 1, 1, Hash40::new("throw"), 1.5, 110, 100, 100, 0, 8.0, 0.0, -1.0, 0.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
                ATTACK_IGNORE_THROW(agent, 2, 1, Hash40::new("throw"), 1.5, 110, 100, 100, 0, 8.0, 0.0, -1.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
                WorkModule::set_int(boma, 1, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_INT_ATTACK_ID);
                AttackModule::set_catch_only_all(boma, true, false);
            }
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Distant Nosferatu, draining: effects.
unsafe extern "C" fn effect_speciallwcapture_c2(agent: &mut L2CAgentBase) {
    loop {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("reflet_rizaia"), false, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia_capture"), Hash40::new("top"), 0, 5, 45, 0, 0, 0, 1, true);
            agent.clear_lua_stack();
            lua_args!(agent, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_INT_EFFECT_HANDLE);
            smash::app::sv_animcmd::LAST_EFFECT_SET_WORK_INT(agent.lua_state_agent);
        }
        wait(agent.lua_state_agent, 30.0);
    }
}

// Distant Nosferatu, ending: effects.
unsafe extern "C" fn effect_speciallwend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_FLAG_MISS) {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("reflet_rizaia"), false, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia"), Hash40::new("top"), 0, 5, 44, 0, 0, 0, 1, true);
        }
        frame(agent.lua_state_agent, 37.0);
        if is_excute(agent) {
            EFFECT_DETACH_KIND(agent, Hash40::new("reflet_rizaia"), -1);
        }
    }
}

// Goetia, draining.
unsafe extern "C" fn game_speciallwcapture_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        smash_script::macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 0.0, 60, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
    loop {
        if WorkModule::get_int64(boma, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_WORK_INT_CATCH_STATUS) != *FIGHTER_REFLET_STATUS_SPECIAL_LW_CATCH_STATUS_NONE as u64 {
            wait(agent.lua_state_agent, 6.0);
            if is_excute(agent) {
                ATTACK(agent, 1, 1, Hash40::new("throw"), 2.5, 60, 100, 100, 0, 8.0, 0.0, -1.0, 0.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
                ATTACK_IGNORE_THROW(agent, 2, 1, Hash40::new("throw"), 2.5, 60, 100, 100, 0, 8.0, 0.0, -1.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
                WorkModule::set_int(boma, 1, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_INT_ATTACK_ID);
                AttackModule::set_catch_only_all(boma, true, false);
            }
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Goetia, draining: effects.
unsafe extern "C" fn effect_speciallwcapture_c3(agent: &mut L2CAgentBase) {
    loop {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("reflet_rizaia"), false, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia_capture"), Hash40::new("top"), 0, 0, 19, 0, 0, 0, 2.3, true);
            agent.clear_lua_stack();
            lua_args!(agent, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_INT_EFFECT_HANDLE);
            smash::app::sv_animcmd::LAST_EFFECT_SET_WORK_INT(agent.lua_state_agent);
        }
        wait(agent.lua_state_agent, 30.0);
    }
}

// Goetia, ending: effects.
unsafe extern "C" fn effect_speciallwend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *FIGHTER_REFLET_STATUS_SPECIAL_LW_CAPTURE_FLAG_MISS) {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("reflet_rizaia"), false, true);
            EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("reflet_rizaia"), Hash40::new("top"), 0, 0, 18, 0, 0, 0, 2.3, true);
        }
        frame(agent.lua_state_agent, 37.0);
        if is_excute(agent) {
            EFFECT_DETACH_KIND(agent, Hash40::new("reflet_rizaia"), -1);
        }
    }
}

// Goetia, draining: sounds.
unsafe extern "C" fn sound_speciallwcapture_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 45.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_reflet_special_l02"));
    }
    wait(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_reflet_special_l01"));
    }
    wait(agent.lua_state_agent, 60.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_reflet_special_l01"));
    }
}

// Distant Nosferatu, ending: slower.
unsafe extern "C" fn game_speciallwend_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.16666);
    frame(agent.lua_state_agent, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 0.6875);
    frame(agent.lua_state_agent, 38.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Goetia, ending: slower.
unsafe extern "C" fn game_speciallwend_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.33333);
    frame(agent.lua_state_agent, 18.0);
    FT_MOTION_RATE(agent, 0.92857);
    frame(agent.lua_state_agent, 32.0);
    FT_MOTION_RATE(agent, 0.66666);
    frame(agent.lua_state_agent, 38.0);
    FT_MOTION_RATE(agent, 1.0);
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhold", 2 => effect_specialnhold_c2, 3 => effect_specialnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnhold", 2 => effect_specialnhold_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnstart", 3 => effect_specialnstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialntronstart", 2 => game_specialntronstart_c2, 3 => game_specialntronstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialntronend", 2 => game_specialntronend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairntronend", 2 => game_specialntronend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 2 => sound_specials_c2, 3 => sound_specials_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialairs", 2 => sound_specials_c2, 3 => sound_specials_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 2 => effect_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi2", 2 => sound_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 2 => game_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 2 => effect_specialairhi2_c2);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi2", 2 => sound_specialhi2_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwcapture", 2 => game_speciallwcapture_c2, 3 => game_speciallwcapture_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwend", 2 => game_speciallwend_c2, 3 => game_speciallwend_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwstart", 2 => effect_speciallwstart_c2, 3 => effect_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwcapture", 2 => effect_speciallwcapture_c2, 3 => effect_speciallwcapture_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwend", 2 => effect_speciallwend_c2, 3 => effect_speciallwend_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwstart", 3 => sound_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwcapture", 3 => sound_speciallwcapture_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwcapture", 2 => game_speciallwcapture_c2, 3 => game_speciallwcapture_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwend", 2 => game_speciallwend_c2, 3 => game_speciallwend_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwstart", 2 => effect_speciallwstart_c2, 3 => effect_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwcapture", 2 => effect_speciallwcapture_c2, 3 => effect_speciallwcapture_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwend", 2 => effect_speciallwend_c2, 3 => effect_speciallwend_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwstart", 3 => sound_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwcapture", 3 => sound_speciallwcapture_c3);
}
