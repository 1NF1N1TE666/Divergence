use super::*;
use config::Special;

unsafe extern "C" fn game_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
}

unsafe extern "C" fn effect_specialnloop_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 8.3, 9.5, 0, 0, 0, 2, true);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 8.3, 10.5, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.15, 0.3);
        FLASH(agent, 1, 0.3, 0.3, 0.5);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnloop_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 9.8, 10, 0, 0, 0, 2, true);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 9.8, 11, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.15, 0.3);
        FLASH(agent, 1, 0.3, 0.3, 0.5);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 3.0);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("open"), false, -1.0);
    }
}

unsafe extern "C" fn game_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 5.5);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
        ADD_SPEED_NO_LIMIT(agent, -0.8, 0.0);
    }
    FT_MOTION_RATE(agent, 2.5);
}

unsafe extern "C" fn game_specialairnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 5.5);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
        ADD_SPEED_NO_LIMIT(agent, -0.8, 2.5);
    }
    FT_MOTION_RATE(agent, 2.5);
}

unsafe extern "C" fn effect_specialnloop_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_charge_hold"), Hash40::new("haver"), 0, 1, 5, 0, 0, 0, 0.3, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.2, 12, 0, 4, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.2, 12, 0, 4, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 2, 0, 0, 0, 0, 0, 1.2, 12, 0, 4, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_charge_hold"), false, false);
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 8.3, 9.5, 0, 0, 0, 2, true);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 8.3, 10.5, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.12, 0.6);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnloop_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_charge_hold"), Hash40::new("haver"), 0, 1, 5, 0, 0, 0, 0.3, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_charge_hold"), false, false);
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 9.8, 10, 0, 0, 0, 2, true);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 9.8, 11, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.12, 0.6);
    }
}

unsafe extern "C" fn game_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("close"), false, -1.0);
    }
}

unsafe extern "C" fn effect_specialsstart_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 13, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 3.0);
    for _ in 0..2 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("bust"), 0, 0, 0, 0, 0, 0, 1.8, true);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_specialairsstart_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 13, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("bust"), 0, 0, 0, 0, 0, 0, 2, true);
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    FT_MOTION_RATE(agent, 1.5);
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_illusion_p"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("bust"), 0, 0, 0, 0, 0, 0, 1.8, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, -5, 0, 180, 0, 1.1, true);
            LAST_EFFECT_SET_COLOR(agent, 1, 0.45, 0.1);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_illusion_p"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("bust"), 0, 0, 0, 0, 0, 0, 1.5, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, -5, 0, 180, 0, 1.1, true);
            LAST_EFFECT_SET_COLOR(agent, 1, 0.45, 0.1);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 14.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
        ATTACK(agent, 0, 0, Hash40::new("top"), 13.0, 48, 95, 0, 40, 14.0, 0.0, 8.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.3);
}

unsafe extern "C" fn effect_specialsend_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    for _ in 0..2 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("bust"), 0, 0, 0, 0, 0, 0, 1.8, true);
            FLASH(agent, 1, 0.5, 0.2, 0.784);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 2.0);
    }
    frame(agent.lua_state_agent, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 14.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_damage_fire"), false, true);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialsend_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        agent.clear_lua_stack();
        smash::app::sv_animcmd::SET_AIR(agent.lua_state_agent);
        JostleModule::set_status(boma, false);
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, 25.0, 1);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, 25.0, 1);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_illusion_p"), Hash40::new("top"), 0, 2.5, 0, -25, 0, 0, 1, true);
    }
    for i in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3.5 + i as f32, -6, 155, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.1, 0.2, 0.65);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
        wait(agent.lua_state_agent, 2.0);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 0.6, 0.8, 1, 0.6);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 19.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairsstart_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 19.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, -25, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_specialsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion, 0.0, 1);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 270, 100, 0, 10, 4.5, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 9.0, 80, 100, 0, 25, 8.5, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 1.5);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FOX_ILLUSION_STATUS_WORK_ID_FLAG_AIR_CONTROL);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(agent.lua_state_agent, 20.0);
    FT_MOTION_RATE(agent, 0.85);
}

unsafe extern "C" fn effect_specialsend_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 90, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.1, 0.2, 0.65);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialhihold_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    for _ in 0..3 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 10.0);
    }
    frame(agent.lua_state_agent, 35.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhiholdair_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(agent.lua_state_agent, 10.0);
    }
}

unsafe extern "C" fn game_specialhihold_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.7);
    frame(agent.lua_state_agent, 20.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.9, 366, 20, 0, 20, 8.0, 0.0, 8.0, 0.0, None, None, None, 0.8, 0.6, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 6, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.8);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("head"), 1.4, 366, 80, 0, 70, 5.4, 3.6, 6.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 1, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("head"), 1.4, 90, 100, 10, 0, 5.4, 3.6, 6.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 1, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
        ATTACK(agent, 2, 0, Hash40::new("head"), 1.4, 366, 80, 0, 70, 8.8, 0.6, -0.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 1, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
        ATTACK(agent, 3, 0, Hash40::new("head"), 1.4, 90, 100, 10, 0, 8.8, 0.6, -0.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 1, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
    }
    frame(agent.lua_state_agent, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("head"), 2.3, 55, 281, 0, 75, 13.6, 1.6, 2.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_BODY);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_twist_cyan"), Hash40::new("waist"), -2, 4.5, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_twist_pink"), Hash40::new("waist"), -2, -4.5, 0, 0, 0, 0, 1, true);
    }
    for _ in 0..6 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("waist"), -2, 0, 0, 0, 0, 90, 1.3, 0, 0, 0, 0, 360, 0, true);
            LAST_EFFECT_SET_RATE(agent, 1.3);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("waist"), -4, 4.5, 0, 0, -90, 0, 1.2, true);
            LAST_EFFECT_SET_COLOR(agent, 0.1, 0.8, 1.0);
        }
        wait(agent.lua_state_agent, 1.7);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("waist"), -2, 0, 0, 0, 0, 90, 1, 0, 0, 0, 0, 360, 0, true);
            LAST_EFFECT_SET_RATE(agent, 1.3);
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("waist"), -4, -4.5, 0, 0, -90, 0, 1.2, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.15, 0.5);
        }
        wait(agent.lua_state_agent, 1.7);
    }
    frame(agent.lua_state_agent, 22.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_twist_cyan"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_twist_pink"), false, false);
    }
}

unsafe extern "C" fn effect_specialhibound_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhinone(agent: &mut L2CAgentBase) {
}

unsafe extern "C" fn game_speciallwstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 2.0);
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 361, 100, 30, 0, 14.0, 0.0, 6.5, 0.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwstart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 3.3);
}

unsafe extern "C" fn game_speciallwhit_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn game_speciallwloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwend_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.8);
}

unsafe extern "C" fn effect_speciallwstart_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, false);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 6.5, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
}

unsafe extern "C" fn effect_speciallwstart_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -5, 6, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.8, false);
    }
}

unsafe extern "C" fn effect_speciallwloop_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1.8, true);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 0, 1, 1, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn effect_speciallwloop_c3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.85, true);
        LAST_EFFECT_SET_RATE(agent, 1.3);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 2, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn effect_speciallwhit_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_ref"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.8, true);
    }
}

unsafe extern "C" fn effect_speciallwhit_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_ref"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.5, true);
        LAST_EFFECT_SET_RATE(agent, 2.0);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 6, 4, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.9, 0.2);
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.85, true);
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn game_specialnstart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("open"), false, -1.0);
        ArticleModule::set_rate(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, 1.0 / 1.5);
    }
    frame(agent.lua_state_agent, 5.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnloop_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
}

unsafe extern "C" fn effect_specialnloop_c4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_shot_purple"), Hash40::new("top"), 0, 8.3, 9.5, 0, 0, 0, 1.5, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.3, 12, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.75, 0.35, 1);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -6, 0, 0, 0, 0, 0, 1.2, 3, 0, 3, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnloop_c4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_shot_purple"), Hash40::new("top"), 0, 9.8, 10, 0, 0, 0, 1.5, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 9.8, 12.5, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.75, 0.35, 1);
    }
}

unsafe extern "C" fn game_specialnend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("close"), false, -1.0);
    }
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.77);
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("open"), false, -1.0);
    }
}

unsafe extern "C" fn game_specialnloop_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.53);
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FOX_BLASTER_STATUS_WORK_ID_FLAG_LOOP_ACCEPT);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER_BULLET, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("loop"), false, -1.0);
    }
    frame(agent.lua_state_agent, 11.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_FOX_BLASTER_STATUS_WORK_ID_FLAG_LOOP_ACCEPT);
    }
}

unsafe extern "C" fn effect_specialnloop_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 8.3, 9.5, 0, 0, 0, 1.6, true);
        FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -6, 0, 0, 0, 0, 0, 1.2, 3, 0, 3, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnloop_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_shot"), Hash40::new("top"), 0, 9.8, 10, 0, 0, 0, 1.6, true);
    }
}

unsafe extern "C" fn game_specialnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.63);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_FOX_GENERATE_ARTICLE_BLASTER, Hash40::new("close"), false, -1.0);
    }
}

unsafe extern "C" fn game_specialsstart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.49);
}

unsafe extern "C" fn game_specialairsstart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.5);
}

unsafe extern "C" fn game_specials_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 0.4);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_FOX_GENERATE_ARTICLE_ILLUSION, false, -1);
    }
}

unsafe extern "C" fn game_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 14.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(agent.lua_state_agent, 19.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }
    frame(agent.lua_state_agent, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FOX_ILLUSION_STATUS_WORK_ID_FLAG_AIR_CONTROL);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsstart_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 7.0);
    FT_MOTION_RATE(agent, 1.42);
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 8.2, 0.0);
    }
    frame(agent.lua_state_agent, 23.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 13.7, 45, 165, 0, 44, 4.0, 0.0, 6.5, 6.0, Some(0.0), Some(6.5), Some(25.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.6, 70, 110, 0, 36, 5.3, 0.0, 6.5, 1.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specialairsstart_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 22.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 9.3, 0.0);
    }
    frame(agent.lua_state_agent, 23.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.6, 20, 148, 0, 19, 3.0, 0.0, 6.5, 6.0, Some(0.0), Some(6.5), Some(25.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_sting"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.9, 45, 99, 0, 15, 4.0, 0.0, 6.5, 1.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specials_c5(agent: &mut L2CAgentBase) {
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
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 3.95 * PostureModule::lr(boma), 0.0);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn game_specialairs_c5(agent: &mut L2CAgentBase) {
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
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 4.45 * PostureModule::lr(boma), 0.0);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn game_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 14.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_FOX_ILLUSION_STATUS_WORK_ID_FLAG_AIR_CONTROL);
    }
    frame(agent.lua_state_agent, 16.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn effect_specialsstart_c4(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specials_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_illusion_p"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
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

unsafe extern "C" fn effect_specialairs_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_illusion_p"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1, true);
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

unsafe extern "C" fn effect_specialsend_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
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

unsafe extern "C" fn effect_specialsstart_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 22.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 180, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_specialairsstart_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 5, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 22.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 180, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 3.0);
    }
}

unsafe extern "C" fn effect_specials_c5(agent: &mut L2CAgentBase) {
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
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 180, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

unsafe extern "C" fn effect_specialairs_c5(agent: &mut L2CAgentBase) {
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
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 0, 180, 0, 1, true);
            LAST_EFFECT_SET_COLOR(agent, 1.3, 0.3, 0.5);
        }
        wait(agent.lua_state_agent, 2.0);
    }
}

unsafe extern "C" fn effect_specialsend_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_illusion_start"), Hash40::new("top"), 0, 7, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 10, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.3, 0.25, 0.35);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
}

unsafe extern "C" fn game_specialhihold_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.1);
    frame(agent.lua_state_agent, 11.0);
    FT_MOTION_RATE(agent, 0.45);
}

unsafe extern "C" fn effect_specialhihold_c4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, 0.5, 0, 0, 0, 0, 0.78, true);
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

unsafe extern "C" fn effect_specialhiholdair_c4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, -2, 0, 0, 0, 0, 0.78, true);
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

unsafe extern "C" fn game_specialhihold_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.25);
    frame(agent.lua_state_agent, 35.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialhihold_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, 0.5, 0, 0, 0, 0, 1.1, true);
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

unsafe extern "C" fn effect_specialhiholdair_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, -2, 0, 0, 0, 0, 1.1, true);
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

unsafe extern "C" fn game_specialhi_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 1.7, 60, 184, 0, 47, 5.8, 2.5, -1.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specialhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 6.7, 60, 135, 0, 51, 7.2, 2.5, -1.5, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 1.7, 367, 54, 0, 70, 4.3, 2.5, -1.5, 0.0, None, None, None, 1.0, 1.9, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("hip"), 1.7, 65, 100, 80, 0, 4.3, 2.5, -1.5, 0.0, None, None, None, 1.0, 1.9, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
    }
    wait(agent.lua_state_agent, 38.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("fox_firefox_start"), Hash40::new("waist"), -8, 0, 0, 0, 90, 10, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox"), Hash40::new("rot"), 0.75, -2.8, 2, 90, 0, 0, 0.74, true);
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
        EFFECT_OFF_KIND(agent, Hash40::new("fox_firefox"), false, false);
    }
}

unsafe extern "C" fn effect_specialhi_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flame"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("fox_firefox_start"), Hash40::new("waist"), -8, 0, 0, 0, 90, 10, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("fox_firefox"), Hash40::new("rot"), 0.75, -2.8, 2, 90, 0, 0, 1.26, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
    }
    for _ in 0..10 {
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
        EFFECT_OFF_KIND(agent, Hash40::new("fox_firefox"), false, false);
    }
}

unsafe extern "C" fn effect_specialhifall_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_firefox"), false, false);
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

unsafe extern "C" fn game_specialhilanding_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, true);
    }
    FT_MOTION_RATE(agent, 1.5);
    frame(agent.lua_state_agent, 15.0);
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn game_speciallwstart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 2.2);
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.8, 10, 5, 0, 70, 7.5, 0.0, 6.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 0.8, 24, 18, 0, 70, 7.5, 0.0, 6.5, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
    }
}

unsafe extern "C" fn game_speciallwstart_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 3.0);
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.6, 70, 103, 0, 106, 10.0, 0.0, 6.5, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.6, 70, 113, 0, 106, 10.0, 0.0, 6.5, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
    }
}

unsafe extern "C" fn game_speciallwend_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.05);
}

unsafe extern "C" fn game_speciallwend_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.38);
}

unsafe extern "C" fn effect_speciallwstart_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 1, 1, 0.392);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_green"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        FLASH(agent, 0, 1, 1, 0.353);
        FLASH_FRM(agent, 20, 0, 0.706, 0.392, 0);
        EFFECT_FOLLOW(agent, Hash40::new("fox_flash_green"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start_green"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 0.75, false);
    }
}

unsafe extern "C" fn effect_speciallwloop_c4(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_green"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash_green"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop_green"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_green"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.3, 1, 0.2, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn effect_speciallwhit_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_green"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start_green"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_ref"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_green"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1.5, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop_green"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_speciallwend_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_green"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash_green"), true, true);
        COL_NORMAL(agent);
        EFFECT_FOLLOW(agent, Hash40::new("fox_flash_green"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 0.5, true);
    }
}

unsafe extern "C" fn effect_speciallwstart_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 1, 1, 0.392);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_magenta"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1.33, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0, 0, 0.627);
        FLASH_FRM(agent, 20, 0.706, 0, 0.216, 0);
        EFFECT_FOLLOW(agent, Hash40::new("fox_flash_magenta"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1.33, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start_magenta"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 12, -3, 0, 0, 0, 1.5, true);
    }
}

unsafe extern "C" fn effect_speciallwloop_c5(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_magenta"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash_magenta"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop_magenta"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.33, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_magenta"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 1.33, true);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.1, 0.5, 0.376);
        }
        wait(agent.lua_state_agent, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn effect_speciallwhit_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_magenta"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_start_magenta"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.33, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_ref"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.33, true);
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_flash_magenta"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 2, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_ref_loop_magenta"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.33, true);
    }
}

unsafe extern "C" fn effect_speciallwend_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_loop_magenta"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("fox_ref_flash_magenta"), true, true);
        COL_NORMAL(agent);
        EFFECT_FOLLOW(agent, Hash40::new("fox_flash_magenta"), Hash40::new("reflector"), 1.2, 0, -0.5, 0, 0, 0, 0.67, true);
    }
}

unsafe extern "C" fn game_specialhihold_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.4);
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    FT_MOTION_RATE(agent, 6.0);
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_flying_trail"), Hash40::new("waist"), -5, 0, 0, 90, 0, 90, 1.5, true);
        EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("waist"), -7, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_flying_trail"), false, true);
    }
}

unsafe extern "C" fn effect_specialhihold_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, 0.5, 0, 0, 0, 0, 0.5, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    frame(agent.lua_state_agent, 30.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhiholdair_c2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_firefox_hold"), Hash40::new("top"), 0, -2, 0, 0, 0, 0, 0.5, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
    }
}

unsafe extern "C" fn effect_specialhibound_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_flying_trail"), false, true);
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhilanding_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_flying_trail"), false, true);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhifall_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_flying_trail"), false, true);
        EFFECT(agent, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnloop", 2 => game_specialnloop_c2, 3 => game_specialnloop_c3, 4 => game_specialnloop_c4, 5 => game_specialnloop_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnloop", 2 => game_specialnloop_c2, 3 => game_specialairnloop_c3, 4 => game_specialnloop_c4, 5 => game_specialnloop_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnloop", 2 => effect_specialnloop_c2, 3 => effect_specialnloop_c3, 4 => effect_specialnloop_c4, 5 => effect_specialnloop_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnloop", 2 => effect_specialairnloop_c2, 3 => effect_specialairnloop_c3, 4 => effect_specialairnloop_c4, 5 => effect_specialairnloop_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 3 => game_specialnend_c3, 4 => game_specialnend_c4, 5 => game_specialnend_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnend", 3 => game_specialnend_c3, 4 => game_specialnend_c4, 5 => game_specialnend_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 3 => game_specialnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 2 => effect_specialsstart_c2, 3 => effect_specialsstart_c3, 4 => effect_specialsstart_c4, 5 => effect_specialsstart_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsstart", 2 => effect_specialairsstart_c2, 3 => effect_specialairsstart_c3, 4 => effect_specialsstart_c4, 5 => effect_specialairsstart_c5);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3, 4 => game_specials_c4, 5 => game_specials_c5);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2, 3 => game_specialairs_c3, 4 => game_specials_c4, 5 => game_specialairs_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3, 4 => effect_specials_c4, 5 => effect_specials_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specials_c3, 4 => effect_specialairs_c4, 5 => effect_specialairs_c5);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3, 4 => game_specialsend_c4, 5 => game_specialsend_c5);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3, 4 => game_specialairsend_c4, 5 => game_specialairsend_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3, 4 => effect_specialsend_c4, 5 => effect_specialsend_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3, 4 => effect_specialsend_c4, 5 => effect_specialsend_c5);
    config::custom_acmd!(agent, Special::Side, "sound_specialsend", 2 => sound_specialsend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsend", 2 => sound_specialsend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhihold", 2 => game_specialhihold_c2, 3 => game_specialhihold_c3, 4 => game_specialhihold_c4, 5 => game_specialhihold_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhiholdair", 2 => game_specialhihold_c2, 3 => game_specialhihold_c3, 4 => game_specialhihold_c4, 5 => game_specialhihold_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhihold", 2 => effect_specialhihold_c2, 3 => effect_specialhihold_c3, 4 => effect_specialhihold_c4, 5 => effect_specialhihold_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiholdair", 2 => effect_specialhiholdair_c2, 3 => effect_specialhiholdair_c3, 4 => effect_specialhiholdair_c4, 5 => effect_specialhiholdair_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3, 4 => effect_specialhi_c4, 5 => effect_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhibound", 2 => effect_specialhibound_c2, 3 => effect_specialhibound_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhilanding", 2 => effect_specialhilanding_c2, 3 => effect_specialhinone);
    config::custom_acmd!(agent, Special::Up, "effect_specialhifall", 2 => effect_specialhifall_c2, 3 => effect_specialhinone, 4 => effect_specialhifall_c4);
    config::custom_acmd!(agent, Special::Down, "game_speciallwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3, 4 => game_speciallwstart_c4, 5 => game_speciallwstart_c5);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3, 4 => game_speciallwstart_c4, 5 => game_speciallwstart_c5);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwstart", 2 => effect_speciallwstart_c2, 3 => effect_speciallwstart_c3, 4 => effect_speciallwstart_c4, 5 => effect_speciallwstart_c5);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwstart", 2 => effect_speciallwstart_c2, 3 => effect_speciallwstart_c3, 4 => effect_speciallwstart_c4, 5 => effect_speciallwstart_c5);
    config::custom_acmd!(agent, Special::Down, "game_speciallwhit", 3 => game_speciallwhit_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwhit", 3 => game_speciallwhit_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhit", 2 => effect_speciallwhit_c2, 3 => effect_speciallwhit_c3, 4 => effect_speciallwhit_c4, 5 => effect_speciallwhit_c5);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhit", 2 => effect_speciallwhit_c2, 3 => effect_speciallwhit_c3, 4 => effect_speciallwhit_c4, 5 => effect_speciallwhit_c5);
    config::custom_acmd!(agent, Special::Down, "game_speciallwloop", 2 => game_speciallwloop_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwloop", 2 => game_speciallwloop_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwloop", 2 => effect_speciallwloop_c2, 3 => effect_speciallwloop_c3, 4 => effect_speciallwloop_c4, 5 => effect_speciallwloop_c5);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwloop", 2 => effect_speciallwloop_c2, 3 => effect_speciallwloop_c3, 4 => effect_speciallwloop_c4, 5 => effect_speciallwloop_c5);
    config::custom_acmd!(agent, Special::Down, "game_speciallwend", 3 => game_speciallwend_c3, 4 => game_speciallwend_c4, 5 => game_speciallwend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwend", 3 => game_speciallwend_c3, 4 => game_speciallwend_c4, 5 => game_speciallwend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 4 => game_specialnstart_c4, 5 => game_specialnstart_c5);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 4 => game_specialsstart_c4, 5 => game_specialsstart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 4 => game_specialairsstart_c4, 5 => game_specialairsstart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhilanding", 4 => game_specialhilanding_c4);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwend", 4 => effect_speciallwend_c4, 5 => effect_speciallwend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwend", 4 => effect_speciallwend_c4, 5 => effect_speciallwend_c5, _ => acmd_stub);
}
