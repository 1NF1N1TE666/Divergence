// Zero Suit Samus side special scripts: Plasma Dash (custom 2), a whip dash with no tether.

use super::*;
use config::Special;

// shared hit, speed and rate schedule; attack_sub starts at the dash
unsafe fn plasma_dash(agent: &mut L2CAgentBase, air: bool, attack_sub: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !attack_sub {
        frame(lua_state, 4.0);
        FT_MOTION_RATE(agent, 2.0);
        frame(lua_state, 6.0);
        FT_MOTION_RATE(agent, 1.0);
        if air {
            frame(lua_state, 16.0);
            if is_excute(agent) {
                SET_SPEED_EX(agent, 0.0, 0.3, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            }
        } else {
            frame(lua_state, 15.0);
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 20, 100, 30, 0, 6.0, 0.0, 6.5, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
            }
            frame(lua_state, 20.0);
            if is_excute(agent) {
                AttackModule::clear_all(boma);
            }
        }
        frame(lua_state, 21.0);
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 50, 100, 50, 0, 6.0, 0.0, 8.0, 14.0, Some(0.0), Some(8.0), Some(9.5), 0.8, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, true, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        }
    }
    frame(lua_state, 22.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 8.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 4.0, if air { 1.0 } else { 0.0 }, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.2, 30, 50, 50, 0, 6.0, 0.0, 8.0, 9.5, Some(0.0), Some(8.0), Some(14.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, true, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 1.2, 10, 100, 80, 0, 6.0, 0.0, 8.0, 9.5, Some(0.0), Some(8.0), Some(14.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, true, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        AttackModule::set_size(boma, 0, 5.0);
        AttackModule::set_size(boma, 1, 5.0);
    }
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
        AttackModule::clear(boma, 1, false);
        ATTACK(agent, 2, 1, Hash40::new("top"), 4.267, 35, 53, 0, 94, 9.1, 0.0, 8.0, 14.5, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        SET_SPEED_EX(agent, 2.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

// grounded Plasma Dash
unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    plasma_dash(agent, false, false);
}

// aerial Plasma Dash: small hop, never sets the lasso check
unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    plasma_dash(agent, true, false);
}

// dash part on its own
unsafe extern "C" fn game_specialsattacksub_c2(agent: &mut L2CAgentBase) {
    plasma_dash(agent, false, true);
}

// smoke, electric glow, muzzle glow and speed lines (Sm4sh order and spots)
unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 22.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("szero_whip_c"), Hash40::new("top"), 0, 8.5, 15, 0, -90, 0, 1.2, true);
    }
    for f in 23..33 {
        frame(lua_state, f as f32);
        if is_excute(agent) {
            if f < 28 && f % 2 == 1 {
                EFFECT_FOLLOW(agent, Hash40::new("szerosuit_straight_max"), Hash40::new("top"), 0, 8, 12, 0, 0, 0, 0.8, true);
                LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -4, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
            }
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, 12, 0, 180, 0, 0.8, true);
            if f == 23 {
                LAST_EFFECT_SET_RATE(agent, 0.5);
            }
            if f < 28 {
                EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7, 0, 0, 180, 0, 0.8, true);
                LAST_EFFECT_SET_COLOR(agent, 0.25, 0.85, 1.0);
                LAST_EFFECT_SET_ALPHA(agent, 0.8);
                if f == 23 {
                    LAST_EFFECT_SET_RATE(agent, 0.5);
                }
            }
        }
    }
    frame(lua_state, 33.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szerosuit_straight_max"), false, false);
    }
}

// vanilla whip sounds retimed to the dash
unsafe extern "C" fn sound_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_s02"));
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_s01"));
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_swing_m"));
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsattacksub", 2 => game_specialsattacksub_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specials_c2);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 2 => sound_specials_c2);
    config::custom_acmd!(agent, Special::Side, "sound_specialairs", 2 => sound_specials_c2);
}
