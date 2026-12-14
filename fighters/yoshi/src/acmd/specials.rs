// Yoshi's special move scripts: game, effect, sound and expression for each custom.

use super::*;
use config::Special;

// pulls horizontal speed down to cap
unsafe fn cap_speed_x(agent: &mut L2CAgentBase, cap: f32) {
    let boma = agent.boma();
    let vx = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
    if vx > cap {
        ADD_SPEED_NO_LIMIT(agent, cap - vx, 0.0);
    }
}

// lifts a grounded Yoshi into the air state
unsafe fn to_air(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    }
}

// Neutral special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.7);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        to_air(agent);
        SET_SPEED_EX(agent, 1.3, 0.8, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 45, 100, 50, 0, 4.0, 0.0, 5.0, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 5, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR
        && KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) < 0.5 {
            SET_SPEED_EX(agent, 1.3, 0.8, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("mouth2"), 10.0, 30, 90, 0, 50, 2.5, -1.0, -0.5, 0.0, Some(-12.0), Some(-0.5), Some(0.0), 2.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
    }
    frame(lua_state, 22.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 39.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Neutral special, custom 2: effects.
unsafe extern "C" fn effect_specialn_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("yoshi_tamagoumi"), Hash40::new("mouth1"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_line"), Hash40::new("top"), 0, 8, 1, 0, 0, 0, 1.3, true);
        LAST_EFFECT_SET_COLOR(agent, 0.537, 0.686, 1.0);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 27, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 360, false);
    }
}

// Neutral special, custom 2: sounds.
unsafe extern "C" fn sound_specialn_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 15.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_c2_n01"));
        PLAY_SE_REMAIN(agent, Hash40::new("vc_yoshi_005"));
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_n05"));
    }
}

// Neutral special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.875);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.667);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 16.0);
    if is_excute(agent) {
        GrabModule::set_rebound(boma, true);
    }
    frame(lua_state, 17.0);
    if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_KIND) == *FIGHTER_KIND_KIRBY as u64 {
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("throw"), 4.0, -0.9, -0.5, 0.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_A);
            CATCH(agent, 1, Hash40::new("throw"), 3.5, -2.0, -0.5, 0.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_G);
            CATCH(agent, 2, Hash40::new("top"), 5.9, 0.0, 7.0, 9.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_GA);
        }
    } else {
        if is_excute(agent) {
            CATCH(agent, 0, Hash40::new("mouth2"), 4.0, -0.9, -0.5, 0.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_A);
            CATCH(agent, 1, Hash40::new("mouth2"), 3.5, -2.0, -0.5, 0.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_G);
            CATCH(agent, 2, Hash40::new("top"), 5.9, 0.0, 7.0, 9.0, None, None, None, *FIGHTER_STATUS_KIND_CAPTURE_YOSHI, *COLLISION_SITUATION_MASK_GA);
        }
    }
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 1.0, 0, 50, 0, 70, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR, 2);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
        AttackModule::clear_all(boma);
        GrabModule::set_rebound(boma, false);
    }
}

// Neutral special part 2, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialn2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 10.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 1.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 5.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 1.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_N_FLAG_SWALLOW);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_N_FLAG_SPIT);
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            ADD_SPEED_NO_LIMIT(agent, 0.5, 0.0);
        }
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.19);
}

// Neutral special part 2, custom 3: effects.
unsafe extern "C" fn effect_specialn2_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 18.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("yoshi_tamagoumi_smoke"), Hash40::new("top"), 0, 8, -5, 0, 0, 0, 1.8, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3, -3, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 6, -5, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 0, 0, -5, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
}

// Neutral special part 2, custom 3: sounds.
unsafe extern "C" fn sound_specialn2_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_yoshi_special_n02"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_yoshi_special_n06"));
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_yoshi_006"));
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_n03"));
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_c3_n03"));
    }
}

// Air side special start, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialairsstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_S_FLAG_DISP_EGG);
    }
}

// Air side special start, custom 2: sounds.
unsafe extern "C" fn sound_specialairsstart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_s02"));
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_yoshi_special_c2_s01"));
    }
}

// Air side special start, custom 3: sounds.
unsafe extern "C" fn sound_specialairsstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_s02"));
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_yoshi_special_s01"));
    }
}

// Heavy Egg Roll's air and ground hitboxes
unsafe fn heavy_roll_boxes(agent: &mut L2CAgentBase, bkb: i32) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 61, 0, bkb, 2.8, 0.0, 5.6, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 65, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 60, 61, 0, bkb, 4.0, 0.0, 5.6, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 5, 0.0, 65, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        JostleModule::set_status(agent.boma(), false);
    }
}

// Light Egg Roll's hitbox
unsafe fn light_roll_box(agent: &mut L2CAgentBase, bkb: i32) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 80, 50, 0, bkb, 4.0, 0.0, 5.6, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 32, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        JostleModule::set_status(agent.boma(), false);
    }
}

// Side special loop, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialsloop_c2(agent: &mut L2CAgentBase) {
    heavy_roll_boxes(agent, 84);
}

// Air side special loop, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialairsloop_c2(agent: &mut L2CAgentBase) {
    heavy_roll_boxes(agent, 60);
}

// Side special loop, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialsloop_c3(agent: &mut L2CAgentBase) {
    light_roll_box(agent, 91);
}

// Air side special loop, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairsloop_c3(agent: &mut L2CAgentBase) {
    light_roll_box(agent, 65);
}

// Side special loop, custom 2: sounds.
unsafe extern "C" fn sound_specialsloop_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_STATUS(agent, Hash40::new("se_yoshi_special_c2_s01"));
    }
}

// Side special loop, custom 3: sounds.
unsafe extern "C" fn sound_specialsloop_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        sound!(agent, *MA_MSC_CMD_SOUND_STOP_SE_STATUS);
        PLAY_STATUS(agent, Hash40::new("se_yoshi_special_s01"));
        PLAY_SE(agent, Hash40::new("se_yoshi_special_c3_s05"));
    }
}

// Side special end, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_S_FLAG_HIDE_EGG);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 36.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Side special end, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_S_FLAG_HIDE_EGG);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 36.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Up special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.133);
    if is_excute(agent) {
        cap_speed_x(agent, 0.7);
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            ADD_SPEED_NO_LIMIT(agent, 0.4, 0.0);
        }
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
            to_air(agent);
            SET_SPEED_EX(agent, 0.3, 2.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR
        && StatusModule::prev_situation_kind(boma) == *SITUATION_KIND_GROUND
        && KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) < 1.5 {
            SET_SPEED_EX(agent, 0.3, 2.4, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 2.267);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Up special, custom 2: effects.
unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 5, 90, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, -3, 90, 0, 0, 0.8, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 1, 90, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
}

// Up special, custom 2: sounds.
unsafe extern "C" fn sound_specialhi_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_c2_h01"));
    }
}

// Up special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 4.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_HI_FLAG_EGG_APPEAR);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.667);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.167);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 19.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_HI_FLAG_EGG_SHOOT);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 42.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 80, 100, 80, 0, 7.0, 0.0, 7.0, 10.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HIP);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_LW_FLAG_LANDING_ENABLE);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 80, 72, 0, 60, 5.8, 0.0, 5.5, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
}

// Air down special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 15.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_LW_FLAG_LANDING_ENABLE);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 80, 68, 0, 70, 5.8, 0.0, 0.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 80, 68, 0, 70, 5.8, 0.0, 5.5, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
}

// Down special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 95, 100, 105, 0, 7.0, 0.0, 7.0, 10.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HIP);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_LW_FLAG_LANDING_ENABLE);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 80, 65, 0, 84, 6.8, 0.0, 5.5, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
}

// Air down special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        sv_kinetic_energy!(reset_energy, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, *ENERGY_STOP_RESET_TYPE_AIR, 0.0, 0.0, 0.0, 0.0, 0.0);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.2);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 16.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_YOSHI_STATUS_SPECIAL_LW_FLAG_LANDING_ENABLE);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 80, 65, 0, 84, 6.4, 0.0, 0.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 80, 65, 0, 84, 6.4, 0.0, 5.5, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HIP);
        AttackModule::set_attack_height_all(boma, AttackHeight(*ATTACK_HEIGHT_HIGH), false);
    }
}

// effects of the Crushing custom drop, the burst at height y
unsafe fn crushing_drop(agent: &mut L2CAgentBase, y: f32) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("yoshi_hip_drop_pink"), Hash40::new("top"), 0.0, y, 0.0, 0, 0, 0, 1, true);
    }
    for _ in 0..15 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, -8, -90, 0, 0, 1, true);
        }
        wait(lua_state, 4.0);
    }
}

// Down special, custom 3: effects.
unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_jump_smoke"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 10, 9, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 27.0);
    crushing_drop(agent, 10.0);
}

// Air down special, custom 3: effects.
unsafe extern "C" fn effect_specialairlw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 19.0);
    crushing_drop(agent, 4.0);
}

// Down special landing, custom 3: effects.
unsafe extern "C" fn effect_speciallwlanding_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 3, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

// Down special, custom 3: sounds.
unsafe extern "C" fn sound_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_l01"));
        SET_PLAY_INHIVIT(agent, Hash40::new("se_yoshi_special_l01"), 60);
    }
}

// Down special landing, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallwlanding_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 38.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special landing, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallwlanding_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.3);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special landing, custom 3: sounds.
unsafe extern "C" fn sound_speciallwlanding_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_c3_l02"));
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 2 => effect_specialn_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 2 => effect_specialn_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialn", 2 => sound_specialn_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairn", 2 => sound_specialn_c2);
    config::custom_acmd!(agent, Special::Neutral, "game_specialn2", 3 => game_specialn2_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn2", 3 => game_specialn2_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn2", 3 => effect_specialn2_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn2", 3 => effect_specialn2_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialn2", 3 => sound_specialn2_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairn2", 3 => sound_specialn2_c3);

    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 2 => game_specialairsstart_c2);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsstart", 2 => sound_specialairsstart_c2, 3 => sound_specialairsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsloop", 2 => game_specialsloop_c2, 3 => game_specialsloop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsloop", 2 => game_specialairsloop_c2, 3 => game_specialairsloop_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialsloop", 2 => sound_specialsloop_c2, 3 => sound_specialsloop_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsloop", 2 => sound_specialsloop_c2, 3 => sound_specialsloop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3);

    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialhi_c2);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 2 => sound_specialhi_c2);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 2 => sound_specialhi_c2);

    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_specialairlw_c2, 3 => game_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 3 => effect_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwlanding", 2 => game_speciallwlanding_c2, 3 => game_speciallwlanding_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwlanding", 3 => effect_speciallwlanding_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwlanding", 3 => sound_speciallwlanding_c3);
}
