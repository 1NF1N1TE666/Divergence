use super::*;
use config::Special;
use super::super::status::{close_combat_spent, flaming_resume};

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

unsafe extern "C" fn game_specialhi1_c3(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn game_specialhiend_c4(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn game_specialhiend_c5(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specialairhi_c3(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn game_specialhi_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 0.0, 58, 104, 90, 0, 6.0, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn game_specialhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("neck"), 5.0, 52, 43, 0, 17, 1.9, 0.0, 0.0, 0.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn game_specialhistart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.125);
}

unsafe extern "C" fn game_specialhistart_c5(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.375);
}

unsafe extern "C" fn effect_specialairhi_c4(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specialairhi_c5(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specialairhiend_c5(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specialhiend_c5(agent: &mut L2CAgentBase) {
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

unsafe extern "C" fn effect_specialhistart_c5(agent: &mut L2CAgentBase) {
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

unsafe fn speed_lines(agent: &mut L2CAgentBase, scale: f32) {
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3, -2, 0, 180, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -5, 0, 180, 0, scale * 1.2, true);
    LAST_EFFECT_SET_COLOR(agent, 0.75, 0.88, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 13, -2, 0, 180, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
}

unsafe extern "C" fn game_specials_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 0.92);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        if !close_combat_spent(boma) {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 90, 87, 0, 46, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
            AttackModule::set_attack_keep_rumble(boma, 0, true);
        }
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        if !close_combat_spent(boma) {
            AttackModule::set_size(boma, 0, 3.0);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsend_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.36);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.5, 120, 100, 0, 60, 5.0, 0.0, 4.0, 5.0, Some(0.0), Some(4.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairsend_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.31);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsmissend_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.31);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specials_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if close_combat_spent(agent.module_accessor) {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_aura"), false, true);
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_aura_max"), false, true);
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_jet"), false, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 5.0);
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    loop {
        if is_excute(agent) {
            speed_lines(agent, 1.4);
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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

unsafe extern "C" fn sound_specials_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if !close_combat_spent(boma) {
        config::vanilla_acmd(agent, "sound_specials");
    }
}

unsafe extern "C" fn game_specialsstart_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialshold_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    wait(lua_state, 120.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specials_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 2.17);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 60, 71, 0, 38, 4.35, 0.0, -0.7, 3.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 3.26);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsend_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.18);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairsend_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.17);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairsmissend_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.17);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specialsstart_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
}

unsafe extern "C" fn effect_specialshold_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    config::vanilla_acmd(agent, "effect_specialshold");
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.6);
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specialairshold_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    config::vanilla_acmd(agent, "effect_specialairshold");
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.6);
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specials_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 5, 6, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 5, 6, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.392);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.5);
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_specials_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 0.81);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
    }
    let resume = flaming_resume(boma);
    frame(lua_state, resume.max(4.0));
    if resume < 35.0 {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 25, 100, 75, 0, 3.9, 0.0, -0.7, 3.0, None, None, None, 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HEAD);
            ATTACK(agent, 1, 0, Hash40::new("rot"), 1.1, 366, 100, 50, 0, 3.9, 0.0, -0.7, 3.0, None, None, None, 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HEAD);
            WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
            AttackModule::set_attack_keep_rumble(boma, 0, true);
            AttackModule::set_attack_keep_rumble(boma, 1, true);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 2.9);
        AttackModule::set_size(boma, 1, 2.9);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        let min = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_move_spd_x_"));
        let max = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_tame_spd_x_"));
        let speed = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
        let charge = ((speed - min) / (max - min)).clamp(0.0, 1.0);
        ATTACK(agent, 2, 0, Hash40::new("rot"), 1.4 + 3.4 * charge, 30, 41, 0, 57, 6.3, 0.0, -0.7, 3.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsstart_c10(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.733);
}

unsafe extern "C" fn game_specialsend_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.05);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsend_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.06);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsmissend_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.06);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specialsstart_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialshold_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let hold = if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) { "pikachu_rocket_hold2" } else { "pikachu_rocket_hold" };
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new(hold), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    for i in 0..8 {
        if is_excute(agent) {
            match i {
                0 | 1 => { LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false); }
                2..=4 => { LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false); }
                _ => { LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false); }
            }
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, if i < 2 { 12.0 } else { 10.0 });
    }
}

unsafe extern "C" fn effect_specialairshold_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let hold = if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) { "pikachu_rocket_hold2" } else { "pikachu_rocket_hold" };
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new(hold), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_specials_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    for i in 0..9 {
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.392);
        }
        wait(lua_state, 1.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        if i % 2 == 1 {
            if is_excute(agent) {
                EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            }
        }
        wait(lua_state, 1.0);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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

unsafe extern "C" fn game_specials_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let time = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let charge = (WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32 / time).clamp(0.0, 1.0);
    let full = charge >= 1.0;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        if full {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 120, 64, 0, 47, 4.0, 0.0, -0.7, 3.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 120, 75, 0, 39, 4.0, 0.0, -0.7, 3.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        }
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    FT_MOTION_RATE(agent, 1.22);
    frame(lua_state, 11.0);
    if is_excute(agent) {
        if full {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 4.5 + 10.9 * charge, 120, 64, 0, 50, 3.0, 0.0, -0.7, 3.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("rot"), 4.5 + 10.9 * charge, 120, 77, 0, 40, 3.0, 0.0, -0.7, 3.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsstart_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn effect_specials_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    let full = WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32 >= WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_tame_time_"));
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 5.0);
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
    }
    frame(lua_state, 8.0);
    let mut i = 0;
    loop {
        if full || i == 1 || i == 2 {
            if is_excute(agent) {
                EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 4, 3, 0, 0, 0, 1.4, 1, 1, 1, 0, 0, 360, false);
            }
        }
        i += 1;
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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

unsafe extern "C" fn effect_specialshold_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let hold = if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) { "pikachu_rocket_hold2" } else { "pikachu_rocket_hold" };
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new(hold), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    for i in 0..8 {
        if is_excute(agent) {
            match i {
                0 | 1 => { LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false); }
                2..=4 => { LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false); }
                _ => { LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false); }
            }
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1.0, 1, 1, 1, 0, 0, 360, false);
        }
        wait(lua_state, if i < 2 { 12.0 } else { 10.0 });
    }
}

unsafe extern "C" fn effect_specialairshold_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let hold = if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) { "pikachu_rocket_hold2" } else { "pikachu_rocket_hold" };
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new(hold), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
    }
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1.0, 1, 1, 1, 0, 0, 360, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn game_specials_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.35);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
    }
    frame(lua_state, flaming_resume(boma).max(5.0));
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 30, 29, 0, 23, 2.8, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 2.1);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn effect_specials_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if close_combat_spent(agent.module_accessor) {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_aura"), false, true);
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_aura_max"), false, true);
            EFFECT_OFF_KIND(agent, Hash40::new("pikachu_rocket_jet"), false, true);
        }
    } else {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 5.0);
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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

unsafe extern "C" fn game_specials_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 361, 71, 0, 38, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    FT_MOTION_RATE(agent, 0.35);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 3.0);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsend_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsmissend_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specials_c9(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specials");
}

unsafe extern "C" fn sound_specials_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pikachu_005"));
    }
    if WorkModule::get_int64(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) <= 135 {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_s"));
        }
    } else if WorkModule::get_int64(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) <= 237 {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_m"));
        }
    } else {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_l"));
        }
    }
}

unsafe extern "C" fn game_specials_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 0.97);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 30, 77, 0, 40, 4.0, 0.0, -0.7, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 3.0);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn effect_specialshold_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold2"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 0.8);
        }
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 18.0);
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 15.0);
        }
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 15.0);
        }
    } else {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 0.8);
        }
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 18.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 18.0);
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 15.0);
        }
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 15.0);
        }
    }
}

unsafe extern "C" fn effect_specialairshold_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold2"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 0.8);
        }
    } else {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 0.8);
        }
    }
}

unsafe extern "C" fn game_specials_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 1.0, 361, 78, 0, 40, 4.0, 0.0, -0.7, 6.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    FT_MOTION_RATE(agent, 1.12);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::set_size(boma, 0, 3.0);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specialsend_c13(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.765);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsend_c13(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.629);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairsmissend_c13(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.629);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specialshold_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold2"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 1.5);
        }
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 10.0);
        }
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 10.0);
        }
    } else {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 1.5);
        }
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.6, 4, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.9, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 10.0);
        }
        for _ in 0..3 {
            if is_excute(agent) {
                LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.2, 4, 0, 4, 0, 0, 0, false);
            }
            wait(lua_state, 10.0);
        }
    }
}

unsafe extern "C" fn effect_specialairshold_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_FLICK) {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold2"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 1.5);
        }
    } else {
        frame(lua_state, 1.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("pikachu_rocket_hold"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 1, true);
            LAST_EFFECT_SET_RATE(agent, 1.5);
        }
    }
}

unsafe extern "C" fn effect_specials_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 4, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 4, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 5.0);
    if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    } else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
        if is_excute(agent) {
            EFFECT_FLW_POS(agent, Hash40::new("pikachu_rocket_aura_max"), Hash40::new("head"), 4, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pikachu_rocket_jet"), Hash40::new("head"), [-4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 4, 0, 0, 180, 0, 1.2, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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
    loop {
        if is_excute(agent) {
            FLASH(agent, 0.08, 0.661, 1, 0.471);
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

static mut STRIKE: [(f32, bool); 8] = [(0.0, false); 8];

unsafe extern "C" fn game_specials_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = ((WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32 / 107.0).min(1.0), ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 1.8 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 1.4 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 1.0 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 0.6 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.71);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
        let charge = (WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32 / 107.0).min(1.0);
        let speed = 2.33 + 0.77 * charge;
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed * PostureModule::lr(boma), 0.0);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn effect_specials_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 2.5);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    frame(lua_state, 3.5);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specials_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pikachu_005"));
    }
    if WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) <= 53 {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_s"));
        }
    } else if WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) < 107 {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_m"));
        }
    } else {
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_l"));
        }
    }
}

unsafe extern "C" fn game_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 8.78 + 21.54 * charge } else { 9.30 + 22.80 * charge };
        let kbg = if back { (82.00 - 9.00 * charge).round() } else { (82.00 - 13.00 * charge).round() };
        let bkb = if back { (47.00 - 13.00 * charge).round() as i32 } else { (46.00 - 15.00 * charge).round() as i32 };
        let angle = if back { 55 } else { 43 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 2.53);
}

unsafe extern "C" fn game_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 8.78 + 21.54 * charge } else { 9.30 + 22.80 * charge };
        let kbg = if back { (82.00 - 9.00 * charge).round() } else { (82.00 - 13.00 * charge).round() };
        let bkb = if back { (47.00 - 13.00 * charge).round() as i32 } else { (46.00 - 15.00 * charge).round() as i32 };
        let angle = if back { 55 } else { 43 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.0);
}

unsafe extern "C" fn game_specialairsmissend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 8.78 + 21.54 * charge } else { 9.30 + 22.80 * charge };
        let kbg = if back { (82.00 - 9.00 * charge).round() } else { (82.00 - 13.00 * charge).round() };
        let bkb = if back { (47.00 - 13.00 * charge).round() as i32 } else { (46.00 - 15.00 * charge).round() as i32 };
        let angle = if back { 55 } else { 43 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("head"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, if back { 0.9 } else { 1.1 }, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 4, 5, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.314);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("head"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 4, 5, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.314);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
}

unsafe extern "C" fn sound_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
}

unsafe extern "C" fn game_specials_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = (0.0, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 0.857 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 0.757 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 0.657 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        let y = if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR { 0.557 } else { 0.0 };
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, y);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 0.47);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 5.6 * PostureModule::lr(boma), 0.0);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CALC_ATTACK_POWER);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    wait(lua_state, 27.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn effect_specials_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.1);
    }
    frame(lua_state, 2.5);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.7);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specials_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pikachu_005"));
        PLAY_STATUS(agent, Hash40::new("se_pikachu_special_s02_s"));
    }
}

unsafe extern "C" fn game_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 8.05 } else { 8.28 };
        let angle = if back { 60 } else { 68 };
        let kbg = if back { 73 } else { 75 };
        let bkb = if back { 46 } else { 47 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.92);
}

unsafe extern "C" fn game_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 8.05 } else { 8.28 };
        let angle = if back { 60 } else { 68 };
        let kbg = if back { 73 } else { 75 };
        let bkb = if back { 46 } else { 47 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 6.0);
}

unsafe extern "C" fn game_specialairsmissend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 8.05 } else { 8.28 };
        let angle = if back { 60 } else { 68 };
        let kbg = if back { 73 } else { 75 };
        let bkb = if back { 46 } else { 47 };
        ATTACK(agent, 0, 0, Hash40::new("rot"), damage, angle, kbg, 0, bkb, 4.0, 0.0, -0.7, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 6.0);
    frame(lua_state, 35.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_MISS_END_RUMBLE_2);
    }
}

unsafe extern "C" fn effect_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("head"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 4, 5, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        } else {
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("pikachu_rocket_bomb"), Hash40::new("top"), 0, 4, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("head"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 4, 5, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
    }
}

unsafe extern "C" fn game_specialsstart_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.77);
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3, 4 => game_specials_c4, 5 => game_specials_c5, 6 => game_specials_c6, 7 => game_specials_c7, 8 => game_specials_c8, 9 => game_specials_c9, 10 => game_specials_c10, 11 => game_specials_c11, 12 => game_specials_c12, 13 => game_specials_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, 5 => game_specialsstart_c5, 7 => game_specialsstart_c7, 10 => game_specialsstart_c10, 11 => game_specialsstart_c11, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialsstart_c3, 5 => game_specialsstart_c5, 7 => game_specialsstart_c7, 10 => game_specialsstart_c10, 11 => game_specialsstart_c11, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 4 => game_specialsend_c4, 5 => game_specialsend_c5, 6 => game_specialsend_c6, 7 => game_specialsend_c7, 9 => game_specialsend_c9, 10 => game_specialsend_c10, 13 => game_specialsend_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialsend_c2, 4 => game_specialairsend_c4, 5 => game_specialairsend_c5, 6 => game_specialairsend_c6, 7 => game_specialairsend_c7, 9 => game_specialsend_c9, 10 => game_specialairsend_c10, 13 => game_specialairsend_c13);
    config::custom_acmd!(agent, Special::Side, "effect_specialshold", 2 => effect_specialshold_c2, 7 => effect_specialshold_c7, 10 => effect_specialshold_c10, 11 => effect_specialshold_c11, 12 => effect_specialshold_c12, 13 => effect_specialshold_c13);
    config::custom_acmd!(agent, Special::Side, "effect_specialairshold", 2 => effect_specialairshold_c2, 7 => effect_specialairshold_c7, 10 => effect_specialairshold_c10, 11 => effect_specialairshold_c11, 12 => effect_specialairshold_c12, 13 => effect_specialairshold_c13);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3, 4 => effect_specials_c4, 5 => effect_specials_c5, 6 => effect_specials_c6, 7 => effect_specials_c7, 8 => effect_specials_c8, 9 => effect_specials_c9, 10 => effect_specials_c10, 11 => effect_specials_c11, 13 => effect_specials_c13);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 2 => effect_specialsend_c2, 3 => effect_specialsend_c3, 4 => effect_specialsend_c4, 5 => effect_specialsend_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 2 => effect_specialairsend_c2, 3 => effect_specialairsend_c3, 4 => effect_specialairsend_c4, 5 => effect_specialairsend_c5);
    config::custom_acmd!(agent, Special::Side, "effect_specialsweak", 3 => effect_specialsweak_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi1", 2 => game_specialhi_c2, 3 => game_specialhi1_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi1", 2 => game_specialhi_c2, 3 => game_specialhi1_c3, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialhi_c2, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 2 => game_specialhi_c2, 4 => game_specialhi_c4, 5 => game_specialhi_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 4 => game_specialhistart_c4, 5 => game_specialhistart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialhistart_c2, 4 => game_specialhistart_c4, 5 => game_specialhistart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialhiend", 2 => game_specialhiend_c2, 4 => game_specialhiend_c4, 5 => game_specialhiend_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 2 => game_specialhiend_c2, 4 => game_specialhiend_c4, 5 => game_specialhiend_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhiend", 5 => effect_specialhiend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhiend", 5 => effect_specialairhiend_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi1", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 4 => effect_specialairhi_c4, 5 => effect_specialairhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3, 4 => effect_specialairhi_c4, 5 => effect_specialairhi_c5);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 5 => effect_specialhistart_c5);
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
    config::custom_acmd!(agent, Special::Side, "sound_specials", 3 => sound_specials_c3, 4 => sound_specials_c4, 5 => sound_specials_c5, 6 => sound_specials_c6, 8 => sound_specials_c6, 9 => sound_specials_c9);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "expression_speciallw", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlw", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsmissend", 4 => game_specialairsmissend_c4, 5 => game_specialairsmissend_c5, 6 => game_specialairsmissend_c6, 7 => game_specialairsmissend_c7, 9 => game_specialairsmissend_c9, 10 => game_specialairsmissend_c10, 13 => game_specialairsmissend_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialshold", 7 => game_specialshold_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairshold", 7 => game_specialshold_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 7 => effect_specialsstart_c7, 10 => effect_specialsstart_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsstart", 7 => effect_specialsstart_c7, 10 => effect_specialsstart_c10);
    config::custom_acmd!(agent, Special::Side, "sound_specialsend", 4 => sound_specialsend_c4, 5 => sound_specialsend_c4);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsend", 4 => sound_specialairsend_c4, 5 => sound_specialairsend_c4);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsmissend", 4 => effect_specialairsend_c4, 5 => effect_specialairsend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsmissend", 4 => sound_specialairsend_c4, 5 => sound_specialairsend_c4);
}
