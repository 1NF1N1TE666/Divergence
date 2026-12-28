use super::*;
use config::Special;

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 18.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PICHU_GENERATE_ARTICLE_DENGEKIDAMA, false, -1);
    }
    if is_excute(agent) {
        FT_ADD_DAMAGE(agent, 0.7);
    }
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.25);
    frame(lua_state, 43.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 18.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_PICHU_GENERATE_ARTICLE_DENGEKIDAMA, false, -1);
    }
    if is_excute(agent) {
        FT_ADD_DAMAGE(agent, 0.7);
    }
    FT_MOTION_RATE(agent, 1.39);
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.125);
}

unsafe extern "C" fn game_specialhiend_c2(agent: &mut L2CAgentBase) {
    config::vanilla_acmd(agent, "game_specialhiend");
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.4);
}

unsafe extern "C" fn game_specialairhiend_c2(agent: &mut L2CAgentBase) {
    config::vanilla_acmd(agent, "game_specialairhiend");
    frame(agent.lua_state_agent, 12.0);
    FT_MOTION_RATE(agent, 1.4);
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("rot"), 0, -4, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pichu_denko_elec"), Hash40::new("rot"), 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pichu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("rot"), 0, -4, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialhistart_c4(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.375);
}

unsafe extern "C" fn effect_specialhi2_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -2, 0, 90, 0, 0, 0.4, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

unsafe extern "C" fn effect_specialairhi2_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pichu_denko_elec"), Hash40::new("rot"), 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pichu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("rot"), 0, -2, 0, 90, 0, 0, 0.4, true);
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
    frame(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.7);
    frame(agent.lua_state_agent, 10.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        FT_ADD_DAMAGE(agent, 0.5);
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 270, 103, 0, 40, 4.8, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 270, 103, 35, 0, 3.2, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialhi2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        FT_ADD_DAMAGE(agent, 1.0);
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 270, 103, 0, 40, 4.8, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 270, 103, 35, 0, 3.2, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhistart_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("pichu_cheek_sphistart"), Hash40::new("head"), 0, 0, 0, 0, -90, -90, 1, true);
    }
    frame(agent.lua_state_agent, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhi_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("pichu_denko_elec"), Hash40::new("rot"), 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, true);
        smash::app::sv_animcmd::EFFECT_FLW_POS_UNSYNC_VIS(agent.lua_state_agent);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("pichu_denko_line"), Hash40::new("rot"), 0, 0, 10, 90, 0, 0, 1.5, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("rot"), 0, -4, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.6, 10, 10, 10, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhi_c6(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialairhi1");
}

unsafe extern "C" fn game_specialhistart_c7(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.25);
}

unsafe fn flw_pos_no_stop(agent: &mut L2CAgentBase, effect: Hash40, bone: Hash40, v: [f32; 7]) {
    agent.clear_lua_stack();
    lua_args!(agent, effect, bone, v[0], v[1], v[2], v[3], v[4], v[5], v[6], true);
    smash::app::sv_animcmd::EFFECT_FLW_POS_NO_STOP(agent.lua_state_agent);
    agent.clear_lua_stack();
}

unsafe fn skull_bash_brake(agent: &mut L2CAgentBase, part: f32) {
    let boma = agent.module_accessor;
    let time = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let held = WorkModule::get_int(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32;
    let low = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_move_spd_x_"));
    let high = WorkModule::get_param_float(boma, hash40("param_special_s"), hash40("special_s_tame_spd_x_"));
    let amount = part * (low + (high - low) * (held / time).clamp(0.0, 1.0));
    let speed = WorkModule::get_float(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLOAT_SKULL_BASH_ATTACK_SPEED_X) - amount * PostureModule::lr(boma);
    WorkModule::set_float(boma, speed, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLOAT_SKULL_BASH_ATTACK_SPEED_X);
    sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let time = WorkModule::get_param_float(agent.module_accessor, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let held = WorkModule::get_int(agent.module_accessor, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32;
    let charge = (held / time).clamp(0.0, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_NO_STOP);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        FT_ADD_DAMAGE(agent, 1.5);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.55 + (2.64 - 0.55) * charge, 367, 126, 80, 0, 4.8, 0.0, 4.3, 6.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.38 + (6.6 - 1.38) * charge, 361, 102, 0, 85, 7.6, 0.0, 4.3, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let time = WorkModule::get_param_float(agent.module_accessor, hash40("param_special_s"), hash40("special_s_tame_time_"));
    let held = WorkModule::get_int(agent.module_accessor, *FIGHTER_PIKACHU_STATUS_WORK_ID_INT_SKULL_BASH_HOLD_COUNT) as f32;
    let charge = (held / time).clamp(0.0, 1.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_NONE);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_ATTACK_TRIGGER);
        FT_ADD_DAMAGE(agent, 1.5);
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.15 + (49.6 - 4.15) * charge, 45, 102, 0, 35, 3.2, 0.0, 3.3, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 0.238);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.77 + (33.0 - 2.77) * charge, 361, 87, 0, 38, 3.2, 0.0, 2.3, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 0.286);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.38 + (16.5 - 1.38) * charge, 361, 73, 0, 22, 3.2, 0.0, 2.3, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_BRAKE_TRIGGER);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        skull_bash_brake(agent, 0.357);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.55 + (6.6 - 0.55) * charge, 361, 58, 0, 17, 3.2, 0.0, 2.3, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_HEAD);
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

unsafe extern "C" fn game_specialairsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 3.45);
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialshold_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pichu_elec"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.7, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialshold");
}

unsafe extern "C" fn effect_specialairshold_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pichu_elec"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.7, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialairshold");
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("pichu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1.0);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura_max"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pichu_elec"), Hash40::new("top"), 0, 5, 0, 90, 0, 0, 0.8, true);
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
        EFFECT(agent, Hash40::new("pichu_rocket_bomb"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 0.9, true);
            EffectModule::enable_sync_init_pos_last(boma);
            LAST_EFFECT_SET_COLOR(agent, 0.85, 0.9, 1.0);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 1.13, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.1]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_3) {
            EFFECT_FLW_POS(agent, Hash40::new("pichu_rocket_aura_max"), Hash40::new("head"), 6.5, 0, 0, 90, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            flw_pos_no_stop(agent, Hash40::new("pichu_rocket_jet"), Hash40::new("head"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.25]);
            EffectModule::enable_sync_init_pos_last(boma);
        }
    }
    frame(lua_state, 3.0);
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

unsafe extern "C" fn effect_specialsend_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pichu_elec"), false, true);
    }
    config::vanilla_acmd(agent, "effect_specialsend");
}

unsafe extern "C" fn effect_specialairsend_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pichu_elec"), false, true);
    }
    config::vanilla_acmd(agent, "effect_specialairsend");
}

unsafe extern "C" fn effect_specialsweak_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    config::vanilla_acmd(agent, "effect_specialsweak");
}

unsafe extern "C" fn sound_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_SE(agent, Hash40::new("vc_pichu_special_s02"));
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_1) {
            PLAY_STATUS(agent, Hash40::new("se_pichu_special_s02_s"));
        }
        else if WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_CHARGE_LEVEL_2) {
            PLAY_STATUS(agent, Hash40::new("se_pichu_special_s02_m"));
        }
        else {
            PLAY_STATUS(agent, Hash40::new("se_pichu_special_s02_l"));
        }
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
        FT_ADD_DAMAGE(agent, 3.5);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 361, 100, 10, 0, 11.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 367, 100, 10, 0, 18.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 14.0, 361, 69, 0, 118, 9.3, 0.0, 9.8, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 11.2, 361, 54, 0, 90, 15.2, 0.0, 9.8, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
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
        FT_ADD_DAMAGE(agent, 3.5);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.6, 361, 65, 0, 61, 11.0, 0.0, 10.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 2, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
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
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("pichu_cheek"), Hash40::new("head"), 0, 0, 0, 0, -90, -90, 1, true);
    }
}

unsafe extern "C" fn effect_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("pichu_kaminari_hit2"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 0.8, true);
        EFFECT_FOLLOW(agent, Hash40::new("pichu_kaminari_hit"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 0.9, true);
        EFFECT(agent, Hash40::new("pichu_elec_impact"), Hash40::new("top"), 0, 9, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    for _ in 0..2 {
        if is_excute(agent) {
            BURN_COLOR(agent, 2, 2, 0.5, 0.9);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            BURN_COLOR_FRAME(agent, 2, 2, 2, 0.5, 0);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            BURN_COLOR_NORMAL(agent);
        }
        wait(lua_state, 1.0);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pichu_kaminari_hit2"), false, true);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pichu_kaminari_hit"), false, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1, 10, 12, 10, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1, 10, 12, 10, 0, 0, 0, false);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("pichu_cheek"), false, true);
    }
    frame(lua_state, 34.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_landing_smoke_s"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_speciallwhit_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pichu_special_l01"));
        PLAY_SE(agent, Hash40::new("se_pichu_special_l03"));
        PLAY_SE(agent, Hash40::new("se_common_elec_l_damage"));
    }
}

unsafe extern "C" fn sound_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_pichu_special_l01"));
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_pichu_special_l01"));
    }
}

unsafe extern "C" fn expression_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_attackll"), 0, false, 0x50000000);
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialairsend_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialshold", 2 => effect_specialshold_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialairshold", 2 => effect_specialairshold_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 2 => effect_specialsend_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 2 => effect_specialairsend_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialsweak", 3 => effect_specialsweak_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 3 => sound_specials_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3, 4 => game_specialhistart_c4, 5 => game_specialhistart_c4, 7 => game_specialhistart_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3, 4 => game_specialhistart_c4, 5 => game_specialhistart_c4, 7 => game_specialhistart_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhistart", 5 => effect_specialhistart_c5);
    config::custom_acmd!(agent, Special::Up, "game_specialhi1", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi1", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhiend", 2 => game_specialhiend_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 2 => game_specialairhiend_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi1", 2 => effect_specialhi_c2, 5 => effect_specialhi_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 2 => effect_specialhi_c2, 4 => effect_specialhi2_c4, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi1", 2 => effect_specialairhi_c2, 5 => effect_specialairhi_c5, 6 => effect_specialairhi_c6);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 2 => effect_specialairhi_c2, 4 => effect_specialairhi2_c4);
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
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => acmd_stub, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "expression_speciallw", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlw", 2 => acmd_stub);
}