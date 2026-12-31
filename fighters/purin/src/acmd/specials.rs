use super::*;
use config::Special;
use super::super::status::special_n;

unsafe extern "C" fn game_specialairhil_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1923);
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.22222);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 4.0, 361, 110, 0, 60, 15.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 61.0);
    FT_MOTION_RATE(agent, 1.22222);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 4.0, 361, 110, 0, 60, 15.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 100.0);
    FT_MOTION_RATE(agent, 1.125);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 5.0, 361, 110, 0, 75, 25.143, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 108.0);
}

unsafe extern "C" fn effect_specialairhil_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_utau"), Hash40::new("hip"), 3, 0, 0, 0, 0, 0, 1.875, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 16, -1, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 1, 9, 0, 0, 120, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 1, -11, 0, 0, -120, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
    }
    frame(lua_state, 60.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, -4, 2, 0, 0, 180, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 12, 12, 0, 0, 60, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 12, -8, 0, 0, -60, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
    }
    frame(lua_state, 98.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 17, 12, 0, 0, 45, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, -7, 12, 0, 0, 125, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, 17, -12, 0, 0, -45, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
        EFFECT(agent, Hash40::new("sys_attack_arc"), Hash40::new("top"), 0, -7, -12, 0, 0, -125, 0.9, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.3, 0.45, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.5);
    }
}

unsafe extern "C" fn game_specialairlwl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        if boma.status_frame() < 20 {
            KineticModule::clear_speed_all(boma);
            if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
                StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
                GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            }
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
            SET_SPEED_EX(agent, 0.0, 7.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
        ATTACK(agent, 0, 0, Hash40::new("bust"), 15.0, 88, 65, 0, 80, 3.8, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BAT, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 10.0, 75, 100, 0, 50, 6.706, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) && boma.status_frame() < 20 {
        SET_SPEED_EX(agent, 0.0, 4.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) && boma.status_frame() < 20 {
        SET_SPEED_EX(agent, 0.0, 1.3, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    wait(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 185.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairlwl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 0.36956);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 0.0, 361, 100, 10, 0, 16.0, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 5, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 186.0);
    FT_MOTION_RATE(agent, 0.75);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("bust"), 15.0, 361, 100, 0, 70, 27.941, 0.0, 3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        DamageModule::add_damage(boma, 5.0, 0);
    }
    frame(lua_state, 190.0);
    FT_MOTION_RATE(agent, 1.47755);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairlwl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    frame(lua_state, 130.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairlwl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 72.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 85.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 107.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 140.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 185.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_normal_l"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 4, 2, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialairlwl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 34.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("vc_purin_001"));
        PLAY_STATUS(agent, Hash40::new("se_purin_sleep"));
    }
    wait(lua_state, 100.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_purin_sleep"));
    }
    wait(lua_state, 53.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_purin_sleep"));
        PLAY_STATUS(agent, Hash40::new("vc_purin_002"));
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
    }
    wait(lua_state, 20.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_l01"));
    }
    wait(lua_state, 8.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_l01"));
    }
}

unsafe extern "C" fn effect_specialairlwr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    frame(lua_state, 130.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairlwr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 72.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 85.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 107.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 140.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4.5, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.4, 0.9, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
    frame(lua_state, 185.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_normal_l"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 4, 2, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairn_c2(agent: &mut L2CAgentBase) {
    relentless_box(agent, 7.0, 2.5);
}

unsafe extern "C" fn game_specialairnendl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 7.0, 20, 80, 0, 30, 3.0, 0.0, 4.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 1, 2.0, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 20, 80, 0, 50, 4.5, 0.0, 4.0, 10.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 0, 2.0, false);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_INPUT);
        WorkModule::set_int(boma, *FIGHTER_PURIN_SPECIAL_S_ENERGY_MODE_BRAKE, *FIGHTER_PURIN_STATUS_SPECIAL_S_WORK_INT_ENERGY_MODE);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_CHANGE_ENERGY);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        WorkModule::set_int(boma, *FIGHTER_PURIN_SPECIAL_S_ENERGY_MODE_FALL, *FIGHTER_PURIN_STATUS_SPECIAL_S_WORK_INT_ENERGY_MODE);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_CHANGE_ENERGY);
    }
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 39.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 41.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 40, 100, 22, 0, 4.5, 0.0, 4.0, 13.0, Some(0.0), Some(4.0), Some(3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 0, 2.0, false);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_INPUT);
        WorkModule::set_int(boma, *FIGHTER_PURIN_SPECIAL_S_ENERGY_MODE_BRAKE, *FIGHTER_PURIN_STATUS_SPECIAL_S_WORK_INT_ENERGY_MODE);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_CHANGE_ENERGY);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
        ATTACK(agent, 1, 1, Hash40::new("top"), 5.0, 90, 100, 0, 60, 5.5, 0.0, 4.0, 13.0, Some(0.0), Some(4.0), Some(3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 1, 2.0, false);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        WorkModule::set_int(boma, *FIGHTER_PURIN_SPECIAL_S_ENERGY_MODE_FALL, *FIGHTER_PURIN_STATUS_SPECIAL_S_WORK_INT_ENERGY_MODE);
        WorkModule::on_flag(boma, *FIGHTER_PURIN_STATUS_SPECIAL_S_FLAG_CHANGE_ENERGY);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.2, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 1.5, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 6, 4, -18, 0, -10, 0, 2.2, true);
        FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 0.5, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_impact"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 2, true);
    }
}

unsafe extern "C" fn effect_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 1.3, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 6, 4, 3, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 3, 8, 5, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 0, 1, 2, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 4, 3, 7, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 6, 4, 3, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 3, 8, 5, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_smash_line"), Hash40::new("top"), 6, 4, -5, 0, -10, 0, 1, true);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 0.4, true);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_impact"), Hash40::new("havel"), 0, 0, 1, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn game_specialhil_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.1923);
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.22222);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 4.0, 361, 110, 0, 60, 18.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 61.0);
    FT_MOTION_RATE(agent, 1.22222);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 4.0, 361, 110, 0, 60, 18.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 100.0);
    FT_MOTION_RATE(agent, 1.125);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 6.0, 361, 110, 0, 75, 28.571, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 108.0);
}

unsafe extern "C" fn effect_speciallwl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    frame(lua_state, 130.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, -6, 0, 0, 0, 1, false);
    }
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_speciallwr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("purin_nemuru_start"), Hash40::new("top"), 0, 9, 6.5, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 90, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.4, 0.85);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -3, 90, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.6, 0.3, 1.0);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    wait(lua_state, 6.0);
    frame(lua_state, 130.0);
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("sys_sleep"), Hash40::new("body"), 0, 3, 6, 0, 0, 0, 1, false);
    }
    if is_excute(agent) {
        FLASH(agent, 0.502, 0.314, 0.392, 0.196);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.235, 0.549, 0.392);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 12, 0.941, 0.118, 0.549, 0.157);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe fn relentless_box(agent: &mut L2CAgentBase, y: f32, size: f32) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    for _ in 0..600 {
        if is_excute(agent) {
            if special_n::box_off(boma) {
                AttackModule::clear(boma, 1, false);
            } else {
                ATTACK(agent, 1, 0, Hash40::new("top"), special_n::damage(boma), 30, 0, 0, 30, size, 0.0, y, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, special_n::REHIT, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
                AttackModule::set_attack_keep_rumble(boma, 1, true);
            }
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    relentless_box(agent, 5.0, 1.0);
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 30, 60, 0, 60, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 7.0, 20, 80, 0, 30, 3.0, 0.0, 4.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 1, 2.0, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 20, 80, 0, 50, 4.5, 0.0, 4.0, 10.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 0, 2.0, false);
    }
    for _ in 0..5 {
        wait(lua_state, 1.0);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.15, 0.0);
    }
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 39.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.5, 0.0);
    }
    frame(lua_state, 13.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 40, 100, 22, 0, 4.5, 0.0, 4.0, 13.0, Some(0.0), Some(4.0), Some(3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 0, 2.0, false);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
        ATTACK(agent, 1, 1, Hash40::new("top"), 5.0, 90, 100, 0, 60, 5.5, 0.0, 4.0, 13.0, Some(0.0), Some(4.0), Some(3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 2, 0.0, 5, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_HARISEN, *ATTACK_REGION_PUNCH);
        AttackModule::set_add_reaction_frame(boma, 1, 2.0, false);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.2, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
}

unsafe extern "C" fn game_specialairn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 30, 60, 0, 60, 2.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn effect_specialnkorogaru_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    config::vanilla_acmd(agent, "effect_specialnkorogaru");
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_korogaru_wind"), Hash40::new("body"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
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

unsafe extern "C" fn game_specialn_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        if !special_n::spent(boma) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 67, 0, 69, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
            AttackModule::set_attack_keep_rumble(boma, 0, true);
        }
    }
}

unsafe extern "C" fn game_specialairn_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        if !special_n::spent(boma) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 73, 0, 69, 2.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
            AttackModule::set_attack_keep_rumble(boma, 0, true);
        }
    }
}

unsafe extern "C" fn game_specialnendl_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.36);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.5, 120, 100, 0, 60, 5.0, 0.0, 5.0, 4.0, Some(0.0), Some(5.0), Some(-4.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairnendl_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.31);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn effect_specialnkorogaru_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    config::vanilla_acmd(agent, "effect_specialnkorogaru");
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        speed_lines(agent, 0.8);
    }
}

unsafe extern "C" fn effect_specialnkorogarumax_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    config::vanilla_acmd(agent, "effect_specialnkorogarumax");
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        speed_lines(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialn_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 30, 55, 0, 55, 2.7, 0.0, 5.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialairn_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 30, 53, 0, 55, 2.7, 0.0, 7.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialnstart_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialnhold_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    wait(lua_state, 120.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialnholdmax_c7(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialnturn_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialnendl_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.18);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairnendl_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.17);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairnhitend_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        COL_NORMAL(agent);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialnstartr_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.6);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
}

unsafe extern "C" fn effect_specialnhold_c7(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.6);
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.7, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.35);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialnkorogaru_c7(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.5);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    config::vanilla_acmd(agent, "effect_specialnkorogaru");
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnkorogarumax_c7(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        FLASH(agent, 1, 0.8, 0.1, 0.5);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    config::vanilla_acmd(agent, "effect_specialnkorogarumax");
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe fn flaming_roll(agent: &mut L2CAgentBase, y: f32) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    for _ in 0..600 {
        if is_excute(agent) {
            let x_spd_min = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_min"));
            let x_spd_max = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max"));
            let attack_speed = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("attack_speed"));
            let attack_base1 = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("attack_base1"));
            let attack_base2 = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("attack_base2"));
            let speed = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
            let ratio = ((speed - x_spd_min) / (x_spd_max - x_spd_min)).clamp(0.0, 1.0);
            let charge = special_n::charge(boma);
            *charge = charge.max(ratio);
            if special_n::box_off(boma) {
                AttackModule::clear(boma, 1, false);
                AttackModule::clear(boma, 2, false);
            } else {
                if speed >= attack_speed {
                    ATTACK(agent, 1, 0, Hash40::new("top"), speed * attack_base1 * attack_base2, 25, 100, 75, 0, 2.4, 0.0, y, 0.0, None, None, None, 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
                    AttackModule::set_attack_keep_rumble(boma, 1, true);
                } else {
                    AttackModule::clear(boma, 1, false);
                }
                ATTACK(agent, 2, 0, Hash40::new("top"), 1.1, 366, 100, 50, 0, 2.4, 0.0, y, 0.0, None, None, None, 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 8, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BODY);
                AttackModule::set_attack_keep_rumble(boma, 2, true);
            }
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_specialn_c8(agent: &mut L2CAgentBase) {
    flaming_roll(agent, 5.0);
}

unsafe extern "C" fn game_specialnendl_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.05);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.3 + 2.2 * *special_n::charge(boma), 25, 24, 0, 81, 3.9, 0.0, 5.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairn_c8(agent: &mut L2CAgentBase) {
    flaming_roll(agent, 7.0);
}

unsafe extern "C" fn game_specialairnendl_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.06);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.3 + 2.2 * *special_n::charge(boma), 25, 24, 0, 81, 3.9, 0.0, 7.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialnstart_c8(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.73);
}

unsafe extern "C" fn game_specialnhold_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        *special_n::charge(boma) = 0.0;
    }
}

unsafe extern "C" fn effect_specialnhold_c8(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_specialnkorogaru_c8(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    config::vanilla_acmd(agent, "effect_specialnkorogaru");
    for _ in 0..6 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialnkorogarumax_c8(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    config::vanilla_acmd(agent, "effect_specialnkorogarumax");
    for _ in 0..23 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialnend_c8(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialn_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs() >= WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max")) - 0.05;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 115, 47, 0, 61, 2.5, 0.0, 5.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 115, 58, 0, 59, 2.5, 0.0, 5.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        }
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialairn_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs() >= WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max")) - 0.05;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        if full {
            ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 115, 47, 0, 61, 2.5, 0.0, 7.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        } else {
            ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 115, 58, 0, 59, 2.5, 0.0, 7.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        }
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn effect_specialn_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs() >= WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max")) - 0.05;
    if full {
        loop {
            if is_excute(agent) {
                EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
            }
            wait(lua_state, 3.0);
        }
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
    }
    wait(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
    }
}

unsafe extern "C" fn effect_specialnhold_c9(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 1, 1, 1, 0, 0, 360, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn game_specialnstart_c9(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn game_specialn_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 30, 60, 0, 56, 2.5, 0.0, 5.0, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialairn_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 30, 60, 0, 56, 2.5, 0.0, 7.0, 3.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialn_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.7, 30, 60, 0, 58, 2.5, 0.0, 5.0, 3.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialairn_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.5, 30, 60, 0, 58, 2.5, 0.0, 7.0, 3.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialnendl_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.765);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialnendr_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.765);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairnendl_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.629);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialairnendr_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.629);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn effect_specialn_c11(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialn_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    for _ in 0..600 {
        if is_excute(agent) {
            let x_spd_min = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_min"));
            let x_spd_max = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max"));
            let speed = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
            let ratio = ((speed - x_spd_min) / (x_spd_max - x_spd_min)).clamp(0.0, 1.0);
            let charge = special_n::charge(boma);
            *charge = charge.max(ratio);
            let (tick, blasted) = special_n::shock(boma);
            if *tick < 17 {
                if special_n::box_off(boma) {
                    AttackModule::clear(boma, 1, false);
                } else {
                    ATTACK(agent, 1, 0, Hash40::new("top"), 0.86 + 0.85 * *charge, 367, 126, 80, 0, 3.8, 0.0, 6.0, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
                    AttackModule::set_attack_keep_rumble(boma, 1, true);
                }
            } else if *tick < 20 && !*blasted {
                if *tick == 17 {
                    AttackModule::clear(boma, 1, false);
                }
                ATTACK(agent, 1, 0, Hash40::new("top"), 1.4 + 2.6 * *charge, 30, 20, 0, 114, 5.9, 0.0, 6.0, 2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
                AttackModule::set_attack_keep_rumble(boma, 1, true);
            } else {
                AttackModule::clear(boma, 1, false);
            }
            *tick += 1;
        }
        wait(lua_state, 1.0);
    }
}
unsafe extern "C" fn game_specialairn_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    for _ in 0..600 {
        if is_excute(agent) {
            let x_spd_min = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_min"));
            let x_spd_max = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max"));
            let speed = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
            let ratio = ((speed - x_spd_min) / (x_spd_max - x_spd_min)).clamp(0.0, 1.0);
            let charge = special_n::charge(boma);
            *charge = charge.max(ratio);
            let (tick, blasted) = special_n::shock(boma);
            if *tick < 17 {
                if special_n::box_off(boma) {
                    AttackModule::clear(boma, 1, false);
                } else {
                    ATTACK(agent, 1, 0, Hash40::new("top"), 0.86 + 0.85 * *charge, 367, 126, 80, 0, 3.8, 0.0, 8.0, 2.0, None, None, None, 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
                    AttackModule::set_attack_keep_rumble(boma, 1, true);
                }
            } else if *tick < 20 && !*blasted {
                if *tick == 17 {
                    AttackModule::clear(boma, 1, false);
                }
                ATTACK(agent, 1, 0, Hash40::new("top"), 1.4 + 2.6 * *charge, 30, 20, 0, 114, 5.9, 0.0, 8.0, 2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
                AttackModule::set_attack_keep_rumble(boma, 1, true);
            } else {
                AttackModule::clear(boma, 1, false);
            }
            *tick += 1;
        }
        wait(lua_state, 1.0);
    }
}
unsafe extern "C" fn effect_specialn_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for _ in 0..600 {
        if is_excute(agent) {
            let tick = special_n::shock(boma).0;
            if tick == 1 {
                LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            }
            if (8..39).contains(&tick) {
                if (tick - 8) % 8 == 0 {
                    EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
                }
                if (tick - 8) % 4 == 0 {
                    FLASH(agent, 0.08, 0.661, 1, 0.25);
                } else if (tick - 8) % 4 == 2 {
                    COL_NORMAL(agent);
                }
            }
        }
        wait(lua_state, 1.0);
    }
}
unsafe extern "C" fn effect_specialnhold_c12(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
}
unsafe extern "C" fn effect_specialairnhold_c12(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
}
unsafe extern "C" fn game_specialnend_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.44);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}
unsafe extern "C" fn game_specialairnend_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    FT_MOTION_RATE(agent, 1.91);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}
unsafe extern "C" fn game_specialn_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let mut last = -1;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
    }
    for _ in 0..600 {
        if is_excute(agent) {
            let x_spd_min = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_min"));
            let x_spd_max = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max"));
            let min = x_spd_min;
            let charge = ((WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs() - min) / (x_spd_max - min)).clamp(0.0, 1.0);
            let life_min = WorkModule::get_param_int(boma, hash40("param_special_n"), hash40("life_min")) as f32;
            let life_max = WorkModule::get_param_int(boma, hash40("param_special_n"), hash40("life_max")) as f32;
            let left = WorkModule::get_int(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_INT_LIFE) as f32;
            let done = 1.0 - left / (life_min + (life_max - life_min) * charge);
            let stage = if done < 0.15 { 0 } else if done < 0.36 { 1 } else if done < 0.62 { 2 } else { 3 };
            if stage != last {
                last = stage;
                let air = StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR;
                let y = if air { 7.0 } else { 5.0 };
                let low = if air { 6.0 } else { 4.0 };
                match stage {
                    0 => {
                        ATTACK(agent, 1, 0, Hash40::new("top"), 4.1 + 25.9 * charge, 45, 68, 0, 110, 2.5, 0.0, y, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
                        AttackModule::set_attack_keep_rumble(boma, 1, true);
                    }
                    1 => {
                        ATTACK(agent, 1, 0, Hash40::new("top"), 2.8 + 17.2 * charge, 30, 53, 0, 81, 2.5, 0.0, low, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
                        AttackModule::set_attack_keep_rumble(boma, 1, true);
                    }
                    2 => {
                        ATTACK(agent, 1, 0, Hash40::new("top"), 1.4 + 8.6 * charge, 30, 42, 0, 42, 2.5, 0.0, low, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
                        AttackModule::set_attack_keep_rumble(boma, 1, true);
                    }
                    _ => {
                        ATTACK(agent, 1, 0, Hash40::new("top"), 0.6 + 3.4 * charge, 30, 25, 0, 29, 2.5, 0.0, low, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
                        AttackModule::set_attack_keep_rumble(boma, 1, true);
                    }
                }
                let (tap, full) = match stage {
                    0 => (2.1, 5.25),
                    1 => (1.6, 4.0),
                    2 => (1.0, 2.5),
                    _ => (0.25, 0.63)
                };
                let speed = (tap + (full - tap) * charge) * WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_MOVE_DIR);
                sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
            }
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn effect_specialn_c13(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    for tick in 0..600 {
        if is_excute(agent) {
            match tick % 3 {
                0 => { FLASH(agent, 1, 1, 1, 0.471); }
                1 => { FLASH(agent, 1, 1, 1, 0.196); }
                _ => { COL_NORMAL(agent); }
            }
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_specialnstart_c13(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.7);
}

unsafe extern "C" fn game_specialnend_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        JostleModule::set_status(boma, true);
    }
}

unsafe extern "C" fn game_specialnend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 14.17 + 14.16 * charge } else { 15.00 + 15.00 * charge };
        let kbg = if back { (62.00 - 3.00 * charge).round() } else { (62.00 - 5.00 * charge).round() };
        let bkb = if back { (69.00 - 10.00 * charge).round() as i32 } else { (67.00 - 11.00 * charge).round() as i32 };
        ATTACK(agent, 1, 0, Hash40::new("top"), damage, 37, kbg, 0, bkb, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 1, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 3.0);
}

unsafe extern "C" fn effect_specialnend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 3, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, if back { 0.9 } else { 1.1 }, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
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

unsafe extern "C" fn game_specialairnend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 14.17 + 14.16 * charge } else { 15.00 + 15.00 * charge };
        let kbg = if back { (62.00 - 3.00 * charge).round() } else { (62.00 - 5.00 * charge).round() };
        let bkb = if back { (69.00 - 10.00 * charge).round() as i32 } else { (67.00 - 11.00 * charge).round() as i32 };
        ATTACK(agent, 1, 0, Hash40::new("top"), damage, 37, kbg, 0, bkb, 2.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 1, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 3.0);
}

unsafe extern "C" fn effect_specialairnend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 3, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 3, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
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

unsafe extern "C" fn game_specialnstart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.73);
}

unsafe extern "C" fn game_specialnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 8.75 } else { 9.00 };
        let angle = if back { 42 } else { 62 };
        let kbg = if back { 51 } else { 53 };
        let bkb = if back { 64 } else { 65 };
        ATTACK(agent, 1, 0, Hash40::new("top"), damage, angle, kbg, 0, bkb, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 1, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 2.7);
}

unsafe extern "C" fn effect_specialnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 3, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 3, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        } else {
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn sound_specialnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_purin_landing01"));
    }
}

unsafe extern "C" fn game_specialairnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 8.75 } else { 9.00 };
        let angle = if back { 42 } else { 62 };
        let kbg = if back { 51 } else { 53 };
        let bkb = if back { 64 } else { 65 };
        ATTACK(agent, 1, 0, Hash40::new("top"), damage, angle, kbg, 0, bkb, 2.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HEAD);
        AttackModule::set_attack_keep_rumble(boma, 1, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 2.7);
}

unsafe extern "C" fn effect_specialairnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = special_n::strike(boma);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, 3, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 7, 3, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
    }
}

unsafe extern "C" fn sound_specialairnend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_purin_special_n02"));
    }
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_specialairhil", 2 => game_specialairhil_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhil", 2 => effect_specialairhil_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhir", 2 => game_specialairhil_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhir", 2 => effect_specialairhil_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwl", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwl", 2 => effect_specialairlwl_c2, 3 => effect_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwl", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwr", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwr", 2 => effect_specialairlwr_c2, 3 => effect_specialairlwr_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwr", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialairn_c2, 3 => game_specialairn_c3, 6 => game_specialairn_c6, 7 => game_specialairn_c7, 8 => game_specialairn_c8, 9 => game_specialairn_c9, 10 => game_specialairn_c10, 11 => game_specialairn_c11, 12 => game_specialairn_c12, 13 => game_specialn_c13);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendl", 3 => game_specialairnendl_c3, 4 => game_specialairnend_c4, 5 => game_specialairnend_c5, 6 => game_specialairnendl_c6, 7 => game_specialairnendl_c7, 8 => game_specialairnendl_c8, 11 => game_specialairnendl_c11, 12 => game_specialairnend_c12, 13 => game_specialnend_c13);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendr", 3 => game_specialairnendl_c3, 4 => game_specialairnend_c4, 5 => game_specialairnend_c5, 6 => game_specialairnendl_c6, 7 => game_specialairnendl_c7, 8 => game_specialairnendl_c8, 11 => game_specialairnendr_c11, 12 => game_specialairnend_c12, 13 => game_specialnend_c13);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnhitend", 3 => game_specialairnendl_c3, 7 => game_specialairnhitend_c7);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhil", 2 => game_specialhil_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhil", 2 => effect_specialairhil_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialhir", 2 => game_specialhil_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhir", 2 => effect_specialairhil_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallwl", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwl", 2 => effect_speciallwl_c2, 3 => effect_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwl", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwr", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwr", 2 => effect_speciallwr_c2, 3 => effect_specialairlwr_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwr", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3, 6 => game_specialn_c6, 7 => game_specialn_c7, 8 => game_specialn_c8, 9 => game_specialn_c9, 10 => game_specialn_c10, 11 => game_specialn_c11, 12 => game_specialn_c12, 13 => game_specialn_c13);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendl", 3 => game_specialairnendl_c3, 4 => game_specialnend_c4, 5 => game_specialnend_c5, 6 => game_specialnendl_c6, 7 => game_specialnendl_c7, 8 => game_specialnendl_c8, 11 => game_specialnendl_c11, 12 => game_specialnend_c12, 13 => game_specialnend_c13);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendr", 3 => game_specialairnendl_c3, 4 => game_specialnend_c4, 5 => game_specialnend_c5, 6 => game_specialnendl_c6, 7 => game_specialnendl_c7, 8 => game_specialnendl_c8, 11 => game_specialnendr_c11, 12 => game_specialnend_c12, 13 => game_specialnend_c13);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnkorogaru", 3 => effect_specialnkorogaru_c3, 4 => acmd_stub, 5 => acmd_stub, 6 => effect_specialnkorogaru_c6, 7 => effect_specialnkorogaru_c7, 8 => effect_specialnkorogaru_c8);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnkorogarumax", 4 => acmd_stub, 5 => acmd_stub, 6 => effect_specialnkorogarumax_c6, 7 => effect_specialnkorogarumax_c7, 8 => effect_specialnkorogarumax_c8);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstartr", 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 7 => game_specialnstart_c7, 8 => game_specialnstart_c8, 9 => game_specialnstart_c9, 13 => game_specialnstart_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstartl", 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 7 => game_specialnstart_c7, 8 => game_specialnstart_c8, 9 => game_specialnstart_c9, 13 => game_specialnstart_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstartr", 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 7 => game_specialnstart_c7, 8 => game_specialnstart_c8, 9 => game_specialnstart_c9, 13 => game_specialnstart_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstartl", 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, 7 => game_specialnstart_c7, 8 => game_specialnstart_c8, 9 => game_specialnstart_c9, 13 => game_specialnstart_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnhold", 7 => game_specialnhold_c7, 8 => game_specialnhold_c8);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnhold", 7 => game_specialnhold_c7, 8 => game_specialnhold_c8);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnholdmax", 7 => game_specialnholdmax_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnholdmax", 7 => game_specialnholdmax_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnturn", 7 => game_specialnturn_c7);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnturn", 7 => game_specialnturn_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnstartr", 7 => effect_specialnstartr_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnstartl", 7 => effect_specialnstartr_c7);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnstartr", 7 => effect_specialnstartr_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnstartl", 7 => effect_specialnstartr_c7, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnhold", 7 => effect_specialnhold_c7, 8 => effect_specialnhold_c8, 9 => effect_specialnhold_c9, 12 => effect_specialnhold_c12, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnhold", 7 => effect_specialnhold_c7, 8 => effect_specialnhold_c8, 9 => effect_specialnhold_c9, 12 => effect_specialairnhold_c12, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnholdmax", 7 => effect_specialnhold_c7, 8 => effect_specialnhold_c8, 9 => effect_specialnhold_c9, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnholdmax", 7 => effect_specialnhold_c7, 8 => effect_specialnhold_c8, 9 => effect_specialnhold_c9, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnendl", 4 => effect_specialnend_c4, 5 => effect_specialnend_c5, 8 => effect_specialnend_c8, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnendr", 4 => effect_specialnend_c4, 5 => effect_specialnend_c5, 8 => effect_specialnend_c8, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnendl", 4 => effect_specialairnend_c4, 5 => effect_specialairnend_c5, 8 => effect_specialnend_c8, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnendr", 4 => effect_specialairnend_c4, 5 => effect_specialairnend_c5, 8 => effect_specialnend_c8, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 9 => effect_specialn_c9, 11 => effect_specialn_c11, 12 => effect_specialn_c12, 13 => effect_specialn_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 9 => effect_specialn_c9, 11 => effect_specialn_c11, 12 => effect_specialn_c12, 13 => effect_specialn_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnkorogaruwind", 4 => acmd_stub, 5 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnendl", 5 => sound_specialnend_c5);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnendr", 5 => sound_specialnend_c5);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnendl", 5 => sound_specialairnend_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnendr", 5 => sound_specialairnend_c5, _ => acmd_stub);
}
