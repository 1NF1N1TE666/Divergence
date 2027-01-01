use super::*;
use config::Special;

// speed added over the up special's own path, held until the next call
unsafe fn push_speed(agent: &mut L2CAgentBase, x: f32, y: f32) {
    let x = x * PostureModule::lr(agent.module_accessor);
    if !KineticModule::is_enable_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_STOP) {
        sv_kinetic_energy!(reset_energy, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, *ENERGY_STOP_RESET_TYPE_AIR, 0.0, 0.0, 0.0, 0.0, 0.0);
        KineticModule::enable_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    }
    sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, x, y);
}

// Melee Charge Shot: how charged it is (0 to 1), and how high and far ahead of the fighter the cannon's mouth is
unsafe fn melee_shot(boma: &mut BattleObjectModuleAccessor) -> (f32, f32, f32) {
    let count = WorkModule::get_int(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_WORK_INT_COUNT) as f32;
    let max = WorkModule::get_param_int(boma, hash40("param_special_n"), hash40("cshot_charge_frame")) as f32;
    let mut arm = Vector3f::zero();
    ModelModule::joint_global_position(boma, Hash40::new("armr"), &mut arm, false);
    let ahead = (arm.x - PostureModule::pos_x(boma)) * PostureModule::lr(boma);
    ((count / max).clamp(0.0, 1.0), arm.y - PostureModule::pos_y(boma), ahead + 8.0)
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_BULLET_DISP);
    }
}

unsafe extern "C" fn game_specialnfire_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfire_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfiremax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0 + 12.4 * charge, (40.0 - 8.0 * charge) as u64, (40.0 + 7.0 * charge) as i32, 0, (51.0 + 36.0 * charge) as i32, 2.5 + 5.5 * charge, 0.0, y, z, Some(0.0), Some(y), Some(z + 8.0 + 10.0 * charge), 1.0 + 2.1 * charge, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, (-2.5 - 4.5 * charge) as i32, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_ENERGY);
        ArticleModule::remove_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.8);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0 + 12.4 * charge, (40.0 - 8.0 * charge) as u64, (40.0 + 7.0 * charge) as i32, 0, (51.0 + 36.0 * charge) as i32, 2.5 + 5.5 * charge, 0.0, y, z, Some(0.0), Some(y), Some(z + 8.0 + 10.0 * charge), 1.0 + 2.1 * charge, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, (-2.5 - 4.5 * charge) as i32, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_ENERGY);
        ArticleModule::remove_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_cshot_hold"), false, true);
        EFFECT(agent, Hash40::new("samus_melee_shot"), Hash40::new("top"), 0, y, z, 90, 0, 0, 0.9 + 1.1 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_melee_cone"), Hash40::new("top"), 0, y, z + 4.0 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_melee_cone"), false, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_cshot_hold"), false, true);
        EFFECT(agent, Hash40::new("samus_melee_shot"), Hash40::new("top"), 0, y, z, 90, 0, 0, 0.9 + 1.1 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_melee_cone"), Hash40::new("top"), 0, y, z + 4.0 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_melee_cone"), false, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnfiremax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_cshot_hold"), false, true);
        EFFECT(agent, Hash40::new("samus_melee_shot"), Hash40::new("top"), 0, y, z, 90, 0, 0, 0.9 + 1.1 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_melee_cone"), Hash40::new("top"), 0, y, z + 4.0 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_melee_cone"), false, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnfiremax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, y, z) = melee_shot(boma);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_cshot_hold"), false, true);
        EFFECT(agent, Hash40::new("samus_melee_shot"), Hash40::new("top"), 0, y, z, 90, 0, 0, 0.9 + 1.1 * charge, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_melee_cone"), Hash40::new("top"), 0, y, z + 4.0 + 8.0 * charge, 0, 0, 0, 0.35 + 0.55 * charge, true);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_melee_cone"), false, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let (charge, _, _) = melee_shot(boma);
        STOP_SE(agent, Hash40::new("se_samus_special_n01"));
        PLAY_SE_REMAIN(agent, Hash40::new(if charge <= 0.25 {
            "se_samus_special_n02"
        } else if charge <= 0.625 {
            "se_samus_special_n03"
        } else if charge <= 0.875 {
            "se_samus_special_n04"
        } else {
            "se_samus_special_n05"
        }));
    }
}

unsafe extern "C" fn effect_specialnhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_cshot_hold"), Hash40::new("armr"), 7.98004, -0.50584, -0.25092, -91.2728, -1.7974, 176.373, 1.3, true, 0.471, 0.471, 0.471, 20, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 2.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 1, 12, 0, 12, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_specialairnhold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_cshot_hold"), Hash40::new("armr"), 7.98004, -0.50584, -0.25092, -91.2728, -1.7974, 176.373, 1.3, true, 0.471, 0.471, 0.471, 20, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
        EffectModule::enable_sync_init_pos_last(boma);
    }
}

unsafe extern "C" fn game_special_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.11764);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.33333);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_special_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 34.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialair_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.11764);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 35.0);
    FT_MOTION_RATE(agent, 1.1);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_AIR_CONTROL);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialair_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 34.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_AIR_CONTROL);
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.25);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 58.0);
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 2.4);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 58.0);
}

unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.1);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 33.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_AIR_CONTROL);
    }
    frame(lua_state, 58.0);
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 2.4);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_WEAPON);
    }
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_S_WORK_FLAG_AIR_CONTROL);
    }
    frame(lua_state, 58.0);
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_ACC_X);
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_sphere"));
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, -50.0, 1);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 367, 100, 95, 0, 3.8, 0.0, 4.5, 3.5, Some(0.0), Some(4.5), Some(3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 367, 100, 95, 0, 3.8, 0.0, 8.5, -3.5, Some(0.0), Some(8.5), Some(-3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
        ATTACK(agent, 2, 0, Hash40::new("top"), 2.0, 35, 100, 95, 0, 3.8, 0.0, 4.5, 3.5, Some(0.0), Some(8.5), Some(-3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, -28.0, 1);
        push_speed(agent, 0.3, 0.6);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 40, 116, 0, 76, 9.4, 0.0, 6.5, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 3, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_normal"));
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, 0.0, 1);
        push_speed(agent, 0.0, 0.0);
    }
}

unsafe extern "C" fn game_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_sphere"));
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        SET_SPEED_EX(agent, 2.5, 1.3, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 367, 100, 95, 0, 3.8, 0.0, 4.5, 3.5, Some(0.0), Some(4.5), Some(3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 367, 100, 95, 0, 3.8, 0.0, 8.5, -3.5, Some(0.0), Some(8.5), Some(-3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
        ATTACK(agent, 2, 0, Hash40::new("top"), 2.0, 35, 100, 95, 0, 3.8, 0.0, 4.5, 3.5, Some(0.0), Some(8.5), Some(-3.5), 0.8, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.5, 2.9, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 40, 110, 0, 80, 9.4, 0.0, 6.5, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 3, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.0);
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_normal"));
    }
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_ACC_X);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 92, 32, 0, 144, 5.0, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-1.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 70, 105, 0, 86, 13.5, 0.0, 6.5, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 3, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
    }
    frame(lua_state, 0.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 5.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_HI_FLAG_DISABLE_LR);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 92, 25, 0, 140, 7.0, 0.0, 6.0, 2.0, Some(0.0), Some(6.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        SET_SPEED_EX(agent, 0.0, 5.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 0.2);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 36.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 1.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 70, 100, 0, 90, 11.4, 0.0, 5.2, 1.6, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 3, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_SAMUS_SCREW, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 38.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_screwattack"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, true, 0.471, 0.471, 0.471, 16, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -4, 135, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.8, 1.0);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -4, 135, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.8, 1.0);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -4, 135, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.8, 1.0);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_screwattack"), false, true);
        agent.clear_lua_stack();
        lua_args!(agent, 3, *EFFECT_SUB_ATTRIBUTE_FOLLOW);
        smash::app::sv_animcmd::EFFECT_LIGHT_END(lua_state);
    }
}

unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_screwattack"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, true, 0.471, 0.471, 0.471, 16, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -4, 100, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.8, 1.0);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -4, 100, 0, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.8, 1.0);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_screwattack"), false, true);
        agent.clear_lua_stack();
        lua_args!(agent, 3, *EFFECT_SUB_ATTRIBUTE_FOLLOW);
        smash::app::sv_animcmd::EFFECT_LIGHT_END(lua_state);
    }
}

unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_screwattack"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, true, 0.471, 0.471, 0.471, 16, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
        EFFECT_FOLLOW(agent, Hash40::new("samus_apex_cone"), Hash40::new("top"), 0, 8, 0, -90, 0, 0, 0.7, true);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_apex_cone"), false, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_apex_cone"), Hash40::new("top"), 0, 8, 0, -90, 0, 0, 0.95, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_apex_cone"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_screwattack"), false, true);
        agent.clear_lua_stack();
        lua_args!(agent, 3, *EFFECT_SUB_ATTRIBUTE_FOLLOW);
        smash::app::sv_animcmd::EFFECT_LIGHT_END(lua_state);
    }
}

unsafe extern "C" fn effect_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("samus_screwattack"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, true, 0.471, 0.471, 0.471, 16, 1, 1, 0);
        smash::app::sv_animcmd::EFFECT_FOLLOW_LIGHT(lua_state);
        EFFECT_FOLLOW(agent, Hash40::new("samus_apex_cone"), Hash40::new("top"), 0, 8, 0, -90, 0, 0, 0.7, true);
    }
    frame(lua_state, 34.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_apex_cone"), false, true);
        EFFECT_FOLLOW(agent, Hash40::new("samus_apex_cone"), Hash40::new("top"), 0, 8, 0, -90, 0, 0, 0.95, true);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("samus_apex_cone"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("samus_screwattack"), false, true);
        agent.clear_lua_stack();
        lua_args!(agent, 3, *EFFECT_SUB_ATTRIBUTE_FOLLOW);
        smash::app::sv_animcmd::EFFECT_LIGHT_END(lua_state);
    }
}

unsafe extern "C" fn sound_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_samus_special_h01"));
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_samus_special_h01"));
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
}

unsafe extern "C" fn sound_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_samus_special_h01"));
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_samus_special_h01"));
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_JUMP);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_JUMP);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_WEAPON);
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_sphere"));
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_MV);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_MV);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 0.6);
    if is_excute(agent) {
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_normal"));
    }
    frame(lua_state, 45.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_CHK_CROUCH);
    }
}

unsafe extern "C" fn game_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_WEAPON);
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_sphere"));
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_MV);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_LW_FLAG_MV);
    }
    frame(lua_state, 45.0);
    if is_excute(agent) {
        VisibilityModule::set_int64(boma, hash40("body"), hash40("body_normal"));
    }
}

unsafe extern "C" fn game_specialnstart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.231);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_BULLET_DISP);
    }
}

unsafe extern "C" fn game_specialnfire_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.621);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfire_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.4);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.644);
    frame(lua_state, 48.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfiremax_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.4);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.769);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_BULLET_DISP);
    }
}

unsafe extern "C" fn game_specialnfire_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 0.897);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfire_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 0.867);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 0.889);
    frame(lua_state, 48.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfiremax_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 0.867);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnstart_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.154);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_BULLET_DISP);
    }
}

unsafe extern "C" fn game_specialnfire_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.138);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfire_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.133);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.133);
    frame(lua_state, 48.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnfiremax_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("samus_cshot_shot"), Hash40::new("top"), 4, 6, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 10.7, 7.4, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairnfiremax_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.133);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairnfiremax_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("samus_cshot_shot"), Hash40::new("top"), 4, 3, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_magic"), Hash40::new("top"), 0, 10.7, 7.4, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialnstart_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.154);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_BULLET_DISP);
    }
}

unsafe extern "C" fn game_specialnfire_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.172);
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnfire_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.167);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnfiremax_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.156);
    frame(lua_state, 48.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnfiremax_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("samus_cshot_shot"), Hash40::new("top"), 4, 6, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 10.7, 7.4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairnfiremax_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::shoot_exist(boma, *FIGHTER_SAMUS_GENERATE_ARTICLE_CSHOT, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
        WorkModule::on_flag(boma, *FIGHTER_SAMUS_STATUS_SPECIAL_N_FLAG_SHOOT);
    }
    FT_MOTION_RATE(agent, 1.167);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairnfiremax_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("samus_cshot_shot"), Hash40::new("top"), 4, 3, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.753, 1, 0.706);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 10.7, 7.4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 0.314, 0.314, 0.314, 0);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 3 => game_specialnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 6 => game_specialnstart_c6, 7 => game_specialnstart_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 3 => game_specialnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 6 => game_specialnstart_c6, 7 => game_specialnstart_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfire", 2 => game_specialnfire_c2, 3 => game_specialnfire_c3, 4 => game_specialnfire_c4, 5 => game_specialnfire_c5, 6 => game_specialnfire_c6, 7 => game_specialnfire_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfire", 2 => game_specialairnfire_c2, 3 => game_specialnfire_c3, 4 => game_specialairnfire_c4, 5 => game_specialairnfire_c5, 6 => game_specialairnfire_c6, 7 => game_specialairnfire_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfiremax", 2 => game_specialnfiremax_c2, 3 => game_specialnfiremax_c3, 4 => game_specialnfiremax_c4, 5 => game_specialnfiremax_c5, 6 => game_specialnfiremax_c6, 7 => game_specialnfiremax_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfiremax", 2 => game_specialairnfiremax_c2, 3 => game_specialnfiremax_c3, 4 => game_specialairnfiremax_c4, 5 => game_specialairnfiremax_c5, 6 => game_specialairnfiremax_c6, 7 => game_specialairnfiremax_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnfire", 3 => effect_specialnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnfire", 3 => effect_specialairnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnfiremax", 3 => effect_specialnfiremax_c3, 6 => effect_specialnfiremax_c6, 7 => effect_specialnfiremax_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnfiremax", 3 => effect_specialairnfiremax_c3, 6 => effect_specialairnfiremax_c6, 7 => effect_specialairnfiremax_c7);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnfire", 3 => sound_specialnfire_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnfire", 3 => sound_specialnfire_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnfiremax", 3 => sound_specialnfire_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnfiremax", 3 => sound_specialnfire_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhold", 3 => effect_specialnhold_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnhold", 3 => effect_specialairnhold_c3);
    config::custom_acmd!(agent, Special::Side, "game_special", 2 => game_special_c2, 3 => game_special_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialair", 2 => game_specialair_c2, 3 => game_specialair_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialairhi_c2, 3 => game_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 3 => sound_specialairhi_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 3 => game_specialairlw_c3);
}
