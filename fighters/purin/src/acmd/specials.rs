// Jigglypuff's special move scripts: game, effect, sound and expression for each custom.

use super::*;
use config::Special;
use super::super::status::special_n;

// Air up special left, custom 2: hitboxes and timing.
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

// Air up special left, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairhil_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 27.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 0.5, 270, 1, 1, 0, 30.0, 0.0, 0.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        ATTACK(agent, 1, 1, Hash40::new("bust"), 0.5, 110, 0, 0, 0, 30.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_turn"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.48148);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 61.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 0.5, 270, 1, 1, 0, 30.0, 0.0, 0.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        ATTACK(agent, 1, 1, Hash40::new("bust"), 0.5, 110, 0, 0, 0, 30.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_turn"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 100.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("bust"), 1.0, 270, 1, 1, 0, 45.714, 0.0, 0.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.57142);
    if is_excute(agent) {
        ATTACK(agent, 1, 1, Hash40::new("bust"), 1.0, 110, 0, 0, 0, 45.714, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_turn"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KAMEHIT, *ATTACK_REGION_NONE);
    }
    wait(lua_state, 7.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Air up special left, custom 2: effects.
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

// Air up special left, custom 3: effects.
unsafe extern "C" fn effect_specialairhil_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 5, 0, 0, 0, 90, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 30, 8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 60.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 60, 8, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 5, 0, 0, 0, 90, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    frame(lua_state, 62.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 90, 8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 98.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 120, 11, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 5, 0, 0, 0, 90, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    frame(lua_state, 100.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 150, 11, 0, 0, 0, 0, 0, 0, true);
    }
}



// Air down special left, custom 2: hitboxes and timing.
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

// Air down special left, custom 3: hitboxes and timing.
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

// Air down special left, custom 2: effects.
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

// Air down special left, custom 3: effects.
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
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 4, 2, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}


// Air down special left, custom 3: sounds.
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

// Air down special right, custom 2: effects.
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

// Air down special right, custom 3: effects.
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
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 4, 2, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

// Air neutral special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialairn_c2(agent: &mut L2CAgentBase) {
    relentless_box(agent, 7.0, 2.5);
}

// Air neutral special end left, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairnendl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Air side special, custom 2: hitboxes and timing.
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

// Air side special, custom 3: hitboxes and timing.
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

// Air side special, custom 2: effects.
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

// Air side special, custom 3: effects.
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


// Up special left, custom 2: hitboxes and timing.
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

// Down special left, custom 2: effects.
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



// Down special right, custom 2: effects.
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

// keeps the pass-through roll's second hitbox out, off during the rehit gap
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

// Neutral special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    relentless_box(agent, 5.0, 1.0);
}

// Neutral special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 30, 60, 0, 60, 2.5, 0.0, 5.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

// Side special, custom 2: hitboxes and timing.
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

// Side special, custom 3: hitboxes and timing.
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


// Air neutral special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 30, 60, 0, 60, 2.5, 0.0, 7.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

// installs this file's scripts
// Rollout roll, custom 3: effects (vanilla set + roll wind).
unsafe extern "C" fn effect_specialnkorogaru_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    config::vanilla_acmd(agent, "effect_specialnkorogaru");
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("purin_korogaru_wind"), Hash40::new("body"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_specialairhil", 2 => game_specialairhil_c2, 3 => game_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhil", 2 => effect_specialairhil_c2, 3 => effect_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhir", 2 => game_specialairhil_c2, 3 => game_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhir", 2 => effect_specialairhil_c2, 3 => effect_specialairhil_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwl", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwl", 2 => effect_specialairlwl_c2, 3 => effect_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwl", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwr", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwr", 2 => effect_specialairlwr_c2, 3 => effect_specialairlwr_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwr", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialairn_c2, 3 => game_specialairn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendl", 3 => game_specialairnendl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendr", 3 => game_specialairnendl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnhitend", 3 => game_specialairnendl_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhil", 2 => game_specialhil_c2, 3 => game_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhil", 2 => effect_specialairhil_c2, 3 => effect_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhir", 2 => game_specialhil_c2, 3 => game_specialairhil_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhir", 2 => effect_specialairhil_c2, 3 => effect_specialairhil_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwl", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwl", 2 => effect_speciallwl_c2, 3 => effect_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwl", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwr", 2 => game_specialairlwl_c2, 3 => game_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwr", 2 => effect_speciallwr_c2, 3 => effect_specialairlwr_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwr", 3 => sound_specialairlwl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendl", 3 => game_specialairnendl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendr", 3 => game_specialairnendl_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnkorogaru", 3 => effect_specialnkorogaru_c3);
}
