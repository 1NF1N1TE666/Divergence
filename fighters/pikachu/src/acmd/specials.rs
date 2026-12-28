use super::*;
use config::Special;

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PIKACHU_GENERATE_ARTICLE_DENGEKIDAMA, false, -1);
    }
    FT_MOTION_RATE(agent, 0.77);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.96);
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 0.77);
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PIKACHU_GENERATE_ARTICLE_DENGEKIDAMA, false, -1);
    }
    FT_MOTION_RATE(agent, 1.08);
}

unsafe fn flw_pos_no_stop(agent: &mut L2CAgentBase, effect: Hash40, bone: Hash40, v: [f32; 7]) {
    agent.clear_lua_stack();
    lua_args!(agent, effect, bone, v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
    smash::app::sv_animcmd::EFFECT_FLW_POS_NO_STOP(agent.lua_state_agent);
    agent.clear_lua_stack();
}

unsafe fn skull_bash_brake(agent: &mut L2CAgentBase, amount: f32) {
    let boma = agent.module_accessor;
    let speed = WorkModule::get_float(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLOAT_SKULL_BASH_ATTACK_SPEED_X) - amount * PostureModule::lr(boma);
    WorkModule::set_float(boma, speed, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLOAT_SKULL_BASH_ATTACK_SPEED_X);
    sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let time = WorkModule::get_param_float(agent.module_accessor, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let held = WorkModule::get_int(agent.module_accessor, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32;
    let mul = (5.0 + (10.0 - 5.0) * (held / time).clamp(0.0, 1.0)) / 7.0;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_NO_STOP);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.2 * mul, 367, 126, 80, 0, 6.0, 0.0, 0.3, 5.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 3.0 * mul, 361, 88, 0, 90, 9.5, 0.0, 0.3, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let time = WorkModule::get_param_float(agent.module_accessor, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let held = WorkModule::get_int(agent.module_accessor, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32;
    let mul = (3.0 + (15.0 - 3.0) * (held / time).clamp(0.0, 1.0)) / 7.0;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 15.0 * mul, 45, 88, 0, 80, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    wait(lua_state, 5.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 1.0);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 10.0 * mul, 361, 75, 0, 60, 4.0, 0.0, -1.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    wait(lua_state, 8.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 1.2);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 5.0 * mul, 361, 63, 0, 30, 4.0, 0.0, -1.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 1.5);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 2.0 * mul, 361, 50, 0, 20, 4.0, 0.0, -1.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.7);
}

unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialshold_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pika_elec_purple"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.7, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialshold");
}

unsafe extern "C" fn effect_specialairshold_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pika_elec_purple"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.7, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialairshold");
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pika_elec_purple"), Hash40::new("top"), 0, 5, 0, 90, 0, 0, 0.8, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        }
        for _ in 0..2 {
            if is_excute(agent) {
                FLASH(agent, 0.08, 0.661, 1, 0.25);
            }
            wait(lua_state, 2.0);
            if is_excute(agent) {
                COL_NORMAL(agent);
            }
            wait(lua_state, 2.0);
        }
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            EFFECT_FLW_POS(agent, Hash40::new("pika_rocket_aura_red"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pika_rocket_jet_red"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            EFFECT_FLW_POS(agent, Hash40::new("pika_rocket_aura_red"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pika_rocket_jet_red"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
            EFFECT_FLW_POS(agent, Hash40::new("pika_rocket_aura_max_red"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pika_rocket_jet_red"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 3.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.2, 0.25, 0.471);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.392);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn effect_specialsend_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_elec_purple"), false, true);
    }
    config::vanilla_acmd(agent, "effect_specialsend");
}

unsafe extern "C" fn effect_specialairsend_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_elec_purple"), false, true);
    }
    config::vanilla_acmd(agent, "effect_specialairsend");
}

unsafe extern "C" fn effect_specialsend_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_aura_red"), false, true);
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_aura_max_red"), false, true);
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_jet_red"), false, true);
    }
    config::vanilla_acmd(agent, "effect_specialsend");
}

unsafe extern "C" fn effect_specialairsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("pika_rocket_aura_red"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
        flw_pos_no_stop(agent, Hash40::new("pika_rocket_jet_red"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_aura_red"), false, true);
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_aura_max_red"), false, true);
        EFFECT_OFF_KIND(agent, Hash40::new("pika_rocket_jet_red"), false, true);
    }
}

unsafe extern "C" fn effect_specialsweak_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialsweak");
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 270, 103, 0, 40, 4.8, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        JostleModule::set_status(boma, false);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 270, 103, 35, 0, 3.2, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialhi1_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 361, 100, 0, 30, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    wait(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.7);
    wait(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhiend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_QUICK_ATTACK_PHASE);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_PIKACHU_GENERATE_ARTICLE_SPECIALUPDUMMY, app::ArticleOperationTarget(0));
    }
}

unsafe extern "C" fn game_specialhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_QUICK_ATTACK_PHASE);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_PIKACHU_GENERATE_ARTICLE_SPECIALUPDUMMY, app::ArticleOperationTarget(0));
    }
    FT_MOTION_RATE(agent, 1.6);
}

unsafe extern "C" fn game_specialhiend_c6(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    config::vanilla_acmd(agent, "game_specialairhiend");
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.7);
}

unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let v: [f32; 7] = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pikachu_denko_elec"), Hash40::new("rot"), v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        agent.clear_lua_stack();
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let v: [f32; 7] = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pikachu_denko_elec"), Hash40::new("rot"), v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        agent.clear_lua_stack();
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 0.0, 58, 130, 90, 0, 6.0, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn game_specialhi_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 5.0, 52, 43, 0, 17, 1.9, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn game_specialhistart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.375);
}

unsafe extern "C" fn game_specialhi1_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 2.0, 70, 50, 0, 16, 1.6, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn game_specialhi2_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 3.0, 70, 132, 0, 17, 1.6, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn effect_specialhi2_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -2, 0, 90, 0, 0, 0.5, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

unsafe extern "C" fn effect_specialairhi2_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pikachu_denko_elec"), Hash40::new("rot"), 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -2, 0, 90, 0, 0, 0.5, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.125);
}

unsafe extern "C" fn game_specialhistart_c6(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.375);
}

unsafe extern "C" fn effect_specialairhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let v: [f32; 7] = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.4];
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pikachu_denko_elec"), Hash40::new("rot"), v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        agent.clear_lua_stack();
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 2.1, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhi_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let v: [f32; 7] = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.2];
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pikachu_denko_elec"), Hash40::new("rot"), v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        agent.clear_lua_stack();
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.65, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhiend_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    config::vanilla_acmd(agent, "effect_specialairhiend");
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.65, true);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pikachu_denko_line"), false, true);
    }
}

unsafe extern "C" fn effect_specialhiend_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pikachu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.65, true);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pikachu_denko_line"), false, true);
    }
}

unsafe extern "C" fn effect_specialhistart_c6(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    config::vanilla_acmd(agent, "effect_specialhistart");
    frame(lua_state, 13.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

unsafe fn thunder_burst(agent: &mut L2CAgentBase, end_rate: f32) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.33333);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 361, 100, 10, 0, 11.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 367, 100, 10, 0, 18.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 15.0, 361, 82, 0, 95, 11.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 12.0, 361, 64, 0, 75, 18.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 3.0);
    FT_MOTION_RATE(agent, end_rate);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwhit_c2(agent: &mut L2CAgentBase) {
    thunder_burst(agent, 2.18182);
}

unsafe extern "C" fn game_specialairlwhit_c2(agent: &mut L2CAgentBase) {
    thunder_burst(agent, 2.66667);
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 20.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_KAMINARI_GENERATE);
    }
}

unsafe extern "C" fn game_speciallwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 361, 77, 0, 50, 13.0, 0.0, 10.2, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("pikachu_cheek"), Hash40::new("head"), 0, 0, 0, 0, -90, -90, 1, true);
    }
}

unsafe extern "C" fn effect_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pika_kaminari_hit2_blue"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 0.9, true);
        EFFECT_FOLLOW(agent, Hash40::new("pika_kaminari_hit_blue"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.0, true);
        EFFECT(agent, Hash40::new("pikachu_elec_impact"), Hash40::new("top"), 0, 9, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    for _ in 0..2 {
        if is_excute(agent) {
            BURN_COLOR(agent, 0.3, 0.7, 2, 0.7);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 0.3, 0.7, 2, 0);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
        }
        wait(lua_state, 1.0);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_kaminari_hit2_blue"), false, true);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pika_kaminari_hit_blue"), false, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1, 10, 12, 10, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1, 10, 12, 10, 0, 0, 0, false);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pikachu_cheek"), false, true);
    }
}

unsafe extern "C" fn sound_speciallwhit_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pikachu_001"));
        PLAY_SE(agent, Hash40::new("se_pikachu_special_l03"));
        PLAY_SE(agent, Hash40::new("se_common_elec_l_damage"));
    }
}

unsafe extern "C" fn sound_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pikachu_001"));
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pikachu_special_l01"));
    }
}

unsafe extern "C" fn expression_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_attackll"), 0, false, 0x50000000);
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
}

unsafe extern "C" fn sound_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_SE(agent, Hash40::new("vc_pikachu_005"));
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_s"));
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_m"));
        }
        else {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_l"));
        }
    }
}

unsafe extern "C" fn game_specialhistart_c7(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.25);
}

unsafe extern "C" fn game_specialhi2_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 3.0, 275, 150, 0, 14, 1.6, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
        JostleModule::set_status(boma, false);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialsend_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialshold", 2 => effect_specialshold_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialairshold", 2 => effect_specialairshold_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 2 => effect_specialairsend_c2, 3 => effect_specialairsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsweak", 3 => effect_specialsweak_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi1", 2 => game_specialhi_c2, 3 => game_specialhi_c3, 4 => game_specialhi1_c4, 5 => game_specialhi1_c5, 6 => game_specialhi_c6);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi1", 2 => game_specialhi_c2, 3 => game_specialhi_c3, 4 => game_specialhi1_c4, 5 => game_specialhi1_c5, 6 => game_specialhi_c6);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialhi_c2, 3 => game_specialhi_c3, 4 => game_specialhi2_c4, 6 => game_specialhi_c6, 7 => game_specialhi2_c7);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 2 => game_specialhi_c2, 3 => game_specialhi_c3, 4 => game_specialhi2_c4, 6 => game_specialhi_c6, 7 => game_specialhi2_c7);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3, 4 => game_specialhistart_c4, 6 => game_specialhistart_c6, 7 => game_specialhistart_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3, 4 => game_specialhistart_c4, 6 => game_specialhistart_c6, 7 => game_specialhistart_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhiend", 2 => game_specialhiend_c2, 3 => game_specialhiend_c3, 6 => game_specialhiend_c6);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 2 => game_specialhiend_c2, 3 => game_specialhiend_c3, 6 => game_specialhiend_c6);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiend", 6 => effect_specialhiend_c6, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhiend", 6 => effect_specialairhiend_c6);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi1", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 5 => effect_specialairhi_c5, 6 => effect_specialairhi_c6);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 4 => effect_specialairhi2_c4, 5 => effect_specialairhi_c5, 6 => effect_specialairhi_c6);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 4 => effect_specialhi2_c4, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 6 => effect_specialhistart_c6);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwhit", 2 => game_speciallwhit_c2, 3 => game_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwhit", 2 => game_specialairlwhit_c2, 3 => game_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhit", 2 => effect_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhit", 2 => effect_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwhit", 2 => sound_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwhit", 2 => sound_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Down, "expression_speciallwhit", 2 => expression_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlwhit", 2 => expression_speciallwhit_c2);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 3 => sound_specials_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "expression_speciallw", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlw", 2 => acmd_stub);
}
