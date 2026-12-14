// Falco special scripts: Smash 4 custom specials.

use super::*;
use config::Special;

// Explosive Blaster, drawing.
unsafe extern "C" fn game_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 0.75);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("open"), false, -1.0);
    }
    frame(agent.lua_state_agent, 5.0);
    FT_MOTION_RATE(agent, 0.5);
}

// Burst Blaster, drawing.
unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.45);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("open"), false, -1.0);
    }
}

// Explosive Blaster, shooting: one shot, no loop.
unsafe extern "C" fn game_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
    frame(agent.lua_state_agent, 7.0);
    FT_MOTION_RATE(agent, 0.7);
}

// Explosive Blaster, shooting in the air: one shot, no loop.
unsafe extern "C" fn game_specialairnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
    frame(agent.lua_state_agent, 7.0);
    FT_MOTION_RATE(agent, 0.6);
}

// Burst Blaster, shooting: fast.
unsafe extern "C" fn game_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.4);
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FALCO_BLASTER_STATUS_WORK_ID_FLAG_LOOP_ACCEPT);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
    frame(agent.lua_state_agent, 25.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_FALCO_BLASTER_STATUS_WORK_ID_FLAG_LOOP_ACCEPT);
    }
}

// Explosive Blaster, shooting: purple muzzle flash.
unsafe extern "C" fn effect_specialnloop_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_shot_purple"), Hash40::new("top"), -1, 8, 3.5, 0, 0, 0, 1.5, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), -1, 8, 6, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.75, 0.35, 1);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -6, 0, 0, 0, 0, 0, 1.2, 3, 0, 3, 0, 0, 0, false);
    }
}

// Explosive Blaster, shooting in the air: purple muzzle flash.
unsafe extern "C" fn effect_specialairnloop_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_shot_purple"), Hash40::new("top"), -1, 10, 5, 0, 0, 0, 1.5, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), -1, 10, 7.5, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.75, 0.35, 1);
    }
}

// Burst Blaster, shooting: bigger muzzle flash.
unsafe extern "C" fn effect_specialnloop_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_blaster_shot"), Hash40::new("top"), -1, 8, 3.5, 0, 0, 0, 1.6, true);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -6, 0, 0, 0, 0, 0, 1.2, 3, 0, 3, 0, 0, 0, false);
    }
}

// Burst Blaster, shooting in the air: bigger muzzle flash.
unsafe extern "C" fn effect_specialairnloop_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_blaster_shot"), Hash40::new("top"), -1, 10, 5, 0, 0, 0, 1.6, true);
    }
}

// Explosive Blaster, ending.
unsafe extern "C" fn game_specialnend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.94);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("close"), false, -1.0);
    }
}

// Burst Blaster, ending.
unsafe extern "C" fn game_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.6);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_BLASTER, Hash40::new("close"), false, -1.0);
    }
}

// Falco Phase, charging: fast.
unsafe extern "C" fn game_specialsstart_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.34);
}

// Falco Phase, charging in the air: fast.
unsafe extern "C" fn game_specialairsstart_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.5);
}

// Falco Phase, charging: effects.
unsafe extern "C" fn effect_specialsstart_c2(agent: &mut L2CAgentBase) {
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.878, 0.878, 0.878, 0.353);
        }
        wait(agent.lua_state_agent, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 4.0);
    }
}

// Falco Phase, dashing: intangible, no hitbox.
unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.4);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FALCO_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
}

// Falco Phase, dashing: effects.
unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_vision_p"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
            FLASH(agent, 0.878, 0.878, 0.878, 0.353);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

// Falco Phase, ending.
unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Falco Phase, dashing in the air: effects.
unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_vision_p"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.878, 0.878, 0.878, 0.353);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

// Falco Phase, ending in the air.
unsafe extern "C" fn game_specialairsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FALCO_ILLUSION_STATUS_WORK_ID_FLAG_AIR_CONTROL);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Falco Phase, ending: effects.
unsafe extern "C" fn effect_specialsend_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("falco_vision_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            FLASH(agent, 0.878, 0.878, 0.878, 0.353);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

// Falco Charge, charging: bursts forward with a hit.
unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.68);
    frame(agent.lua_state_agent, 5.0);
    FT_MOTION_RATE(agent, 1.02);
    frame(agent.lua_state_agent, 15.0);
    FT_MOTION_RATE(agent, 0.68);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 5.2, 0.0);
    }
    frame(agent.lua_state_agent, 16.0);
    FT_MOTION_RATE(agent, 1.36);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 40, 60, 0, 85, 3.0, 0.0, 7.0, 6.0, Some(0.0), Some(7.0), Some(25.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.0, 65, 40, 0, 70, 4.0, 0.0, 7.0, 1.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

// Falco Charge, ending.
unsafe extern "C" fn game_specialsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

// Falco Charge, charging: effects.
unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("falco_vision_start"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

// Falco Charge, dashing: effects.
unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
            LAST_EFFECT_SET_RATE(agent, 1.5);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

// Falco Charge, charging in the air: bursts forward with a hit.
unsafe extern "C" fn game_specialairsstart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 5.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 15.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 5.2, 0.0);
    }
    frame(agent.lua_state_agent, 16.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 40, 60, 0, 85, 3.0, 0.0, 7.0, 6.0, Some(0.0), Some(7.0), Some(25.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.0, 65, 40, 0, 70, 4.0, 0.0, 7.0, 1.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

// Falco Charge, ending in the air.
unsafe extern "C" fn game_specialairsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FALCO_ILLUSION_STATUS_WORK_ID_FLAG_AIR_CONTROL);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

// Falco Charge, charging in the air: effects.
unsafe extern "C" fn effect_specialairsstart_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("falco_vision_start"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

// Falco Charge, dashing in the air: effects.
unsafe extern "C" fn effect_specialairs_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
            LAST_EFFECT_SET_RATE(agent, 1.5);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

// Falco Charge, dashing: short burst, the strong hit ends after 1 frame.
unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.6);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            KineticModule::clear_speed_all(boma);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 2.5 * PostureModule::lr(boma), 0.0);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Falco Charge, ending: effects.
unsafe extern "C" fn effect_specialsend_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("falco_vision_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
}

// Fast Fire Bird, charging: fast, no hitbox.
unsafe extern "C" fn game_specialhihold_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.1);
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 0.45);
}

// Distant Fire Bird, charging: slow, no hitbox.
unsafe extern "C" fn game_specialhihold_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.25);
    frame(agent.lua_state_agent, 35.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Fast Fire Bird, charging: effects.
unsafe extern "C" fn effect_specialhihold_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird_hold"), Hash40::new("top"), 0, 0.5, 0, 0, 0, 0, 0.78, true);
    }
    loop {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.73, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 1.5);
            BURN_COLOR(agent, 2, 0.1, 0, 0.7);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 1, 0.2, 0.1, 0);
        }
        wait(agent.lua_state_agent, 3.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
            FLASH(agent, 1, 0.5, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Fast Fire Bird, charging in the air: effects.
unsafe extern "C" fn effect_specialhiholdair_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird_hold"), Hash40::new("top"), 0, -2, 0, 0, 0, 0, 0.78, true);
    }
    loop {
        if is_excute(agent) {
            BURN_COLOR(agent, 2, 0.1, 0, 0.7);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 1, 0.2, 0.1, 0);
        }
        wait(agent.lua_state_agent, 3.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
            FLASH(agent, 1, 0.5, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Distant Fire Bird, charging: effects.
unsafe extern "C" fn effect_specialhihold_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird_hold"), Hash40::new("top"), 0, 0.5, 0, 0, 0, 0, 1.1, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
    }
    loop {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.73, 0, 0, 0, 0, 0, 0, false);
            LAST_EFFECT_SET_RATE(agent, 1.5);
            BURN_COLOR(agent, 2, 0.1, 0, 0.7);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 1, 0.2, 0.1, 0);
        }
        wait(agent.lua_state_agent, 3.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
            FLASH(agent, 1, 0.5, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Distant Fire Bird, charging in the air: effects.
unsafe extern "C" fn effect_specialhiholdair_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird_hold"), Hash40::new("top"), 0, -2, 0, 0, 0, 0, 1.1, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
    }
    loop {
        if is_excute(agent) {
            BURN_COLOR(agent, 2, 0.1, 0, 0.7);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 1, 0.2, 0.1, 0);
        }
        wait(agent.lua_state_agent, 3.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
            FLASH(agent, 1, 0.5, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

// Fast Fire Bird, flying: one hit.
unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 2.0, 80, 40, 0, 68, 4.4, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
}

// Distant Fire Bird, flying: strong burst, then trapping hits.
unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 8.0, 361, 45, 0, 65, 11.0, 0.0, 0.0, 0.0, None, None, None, 1.5, 0.8, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 2.0, 367, 54, 0, 70, 3.3, 4.2, -3.1, -1.5, None, None, None, 1.0, 1.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("hip"), 2.0, 65, 100, 80, 0, 3.3, 4.2, -3.1, -1.5, None, None, None, 1.0, 1.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
    wait(agent.lua_state_agent, 30.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Fast Fire Bird, flying: effects.
unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("falco_firebird_start"), Hash40::new("waist"), -8, 0, 0, 0, 90, 10, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird"), Hash40::new("rot"), 0.75, -1.5, 1.5, 90, 0, 0, 0.63, true);
    }
    for _ in 0..10 {
        if is_excute(agent) {
            FLASH(agent, 1, 0.5, 0, 0.353);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
    frame(agent.lua_state_agent, 21.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_firebird"), false, false);
    }
}

// Distant Fire Bird, flying: effects.
unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flame"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("falco_firebird_start"), Hash40::new("waist"), -8, 0, 0, 0, 90, 10, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("falco_firebird"), Hash40::new("rot"), 0.75, -1.5, 1.5, 90, 0, 0, 1.07, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
    }
    for _ in 0..8 {
        if is_excute(agent) {
            BURN_COLOR(agent, 2, 0.1, 0, 0.5);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 1, 0.2, 0.1, 0);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_firebird"), false, false);
    }
}

// Fast Fire Bird, falling: burning.
unsafe extern "C" fn effect_specialhifall_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_firebird"), false, false);
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 20.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
}

// Fast Fire Bird, landing: slow.
unsafe extern "C" fn game_specialhilanding_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 15.0);
    FT_MOTION_RATE(agent, 2.0);
}

// Accele-Reflector: slow to come out, reflects for 11 frames.
unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 3.0);
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_FALCO_REFLECTOR_KIND_REFLECTOR, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(agent.lua_state_agent, 3.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 4.0);
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("reflector"), 2.0, 361, 30, 0, 35, 3.5, 1.5, 0.0, 0.0, None, None, None, 0.25, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_FALCO_REFLECTOR_KIND_REFLECTOR, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(agent.lua_state_agent, 14.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 17.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_FALCO_REFLECTOR_KIND_REFLECTOR, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
}

// Reflector Void: slow, large kick with a strong hit.
unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 6.0);
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_FALCO_REFLECTOR_KIND_REFLECTOR, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_FALCO_REFLECTOR_KIND_REFLECTOR, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(agent.lua_state_agent, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("reflector"), 9.0, 70, 60, 0, 80, 8.5, 1.2, 0.0, 0.0, None, None, None, 0.5, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 20.0);
    FT_MOTION_RATE(agent, 1.2);
}

// Accele-Reflector: effects.
unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 1, 1, 0.392);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        FLASH(agent, 0, 1, 1, 0.353);
        FLASH_FRM(agent, 20, 0, 0.706, 0.392, 0);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_loop_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_ref_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 7.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_start_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_loop_green"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_flash_green"), true, false);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 0.5, true);
    }
    frame(agent.lua_state_agent, 23.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

// Reflector Void: effects.
unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_loop_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_ref_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_start_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.78, 0.627, 0.392);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0, 0, 0.627);
        FLASH_FRM(agent, 20, 0.706, 0, 0.216, 0);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 15, -3, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 23.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(agent.lua_state_agent, 32.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_loop_magenta"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_flash_magenta"), true, false);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 0.5, true);
    }
}

// Accele-Reflector in the air: effects.
unsafe extern "C" fn effect_specialairlw_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.392);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        FLASH(agent, 0, 1, 1, 0.353);
        FLASH_FRM(agent, 20, 0, 0.706, 0.392, 0);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_loop_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_ref_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 7.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_start_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_loop_green"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_flash_green"), true, false);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_green"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 0.5, true);
    }
    frame(agent.lua_state_agent, 23.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

// Reflector Void in the air: effects.
unsafe extern "C" fn effect_specialairlw_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_loop_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_ref_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        EFFECT_FLW_POS(agent, Hash40::new("falco_ref_start_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.78, 0.627, 0.392);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0, 0, 0.627);
        FLASH_FRM(agent, 20, 0.706, 0, 0.216, 0);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 15, -3, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 23.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(agent.lua_state_agent, 32.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_loop_magenta"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("falco_ref_flash_magenta"), true, false);
        EFFECT_FOLLOW(agent, Hash40::new("falco_flash_magenta"), Hash40::new("reflector"), 1.4, -0.6, 0, 0, 0, 0, 0.5, true);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnloop", 2 => game_specialnloop_c2, 3 => game_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnloop", 2 => game_specialairnloop_c2, 3 => game_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 2 => game_specialnend_c2, 3 => game_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnend", 2 => game_specialnend_c2, 3 => game_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnloop", 2 => effect_specialnloop_c2, 3 => effect_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnloop", 2 => effect_specialairnloop_c2, 3 => effect_specialairnloop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 2 => game_specialsstart_c2, 3 => game_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 2 => game_specialairsstart_c2, 3 => game_specialairsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 2 => effect_specialsstart_c2, 3 => effect_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsstart", 2 => effect_specialsstart_c2, 3 => effect_specialairsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialairsend_c2, 3 => game_specialairsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhihold", 2 => game_specialhihold_c2, 3 => game_specialhihold_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhiholdair", 2 => game_specialhihold_c2, 3 => game_specialhihold_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhihold", 2 => effect_specialhihold_c2, 3 => effect_specialhihold_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiholdair", 2 => effect_specialhiholdair_c2, 3 => effect_specialhiholdair_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhifall", 2 => effect_specialhifall_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialhilanding", 2 => game_specialhilanding_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_specialairlw_c2, 3 => effect_specialairlw_c3);
}
