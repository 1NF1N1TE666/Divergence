// Luma: ACMD scripts for the custom specials.

use super::*;
use config::Special;

// Luma Warp
unsafe extern "C" fn effect_specialnstart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_warp"), Hash40::new("trans"), 0, 4, 2, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.3);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_impact_light"), Hash40::new("trans"), 0, 4, 2, 0, 0, 0, 0.6, 1, 1, 1, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_specialnfly_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        WHOLE_HIT(agent, *HIT_STATUS_XLU);
        VisibilityModule::set_whole(boma, false);
    }
}

unsafe extern "C" fn game_specialnend_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        KineticModule::clear_speed_all(boma);
        WHOLE_HIT(agent, *HIT_STATUS_XLU);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 1.0, 361, 35, 0, 35, 8.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0.0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialnend_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_warp"), Hash40::new("trans"), 0, 4, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_impact_light"), Hash40::new("trans"), 0, 4, 2, 0, 0, 0, 0.7, 1, 1, 1, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_specialnend_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rosetta_special_n03"));
    }
}

// Power Luma Shot
unsafe extern "C" fn game_specialnfly_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 38, 100, 0, 70, 5.0, 0.0, 4.0, 1.2, None, None, None, 1.12, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -2.5, 0.0, 45, true, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn effect_specialnfly_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROSETTA_TICO_INSTANCE_WORK_ID_FLAG_TOGGLE_TWINKLE_EFFECT);
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
    for _ in 0..8 {
        if is_excute(agent) {
            if WorkModule::get_float(boma, *WEAPON_ROSETTA_TICO_STATUS_SPECIAL_N_COMMON_WORK_FLOAT_RATE) < 1.0 {
                EFFECT_FOLLOW(agent, Hash40::new("rosetta_ticoshot_tico"), Hash40::new("top"), 0, 3.5, 0, 0, 0, 0, 1, true);
            } else {
                EFFECT_FOLLOW(agent, Hash40::new("rosetta_ticoshot_tico"), Hash40::new("top"), 0, 3.5, 0, 0, 0, 0, 1.5, true);
            }
        }
        wait(lua_state, 35.0);
    }
}

// Floaty Star Bit and Shooting Star Bit
unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROSETTA_TICO_STATUS_SPECIAL_S_WORK_FLAG_SHOOT);
    }
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 21.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_strapiece_start"), Hash40::new("hip"), 5, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 18.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rosetta_special_s01"));
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROSETTA_TICO_STATUS_SPECIAL_S_WORK_FLAG_SHOOT);
    }
}

unsafe extern "C" fn sound_specials_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rosetta_special_s01"));
    }
}

// Guardian Luma
unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("hip"), 5.0, 75, 80, 0, 75, 3.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0.0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        PostureModule::set_scale(boma, 1.2, false);
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.5, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.8, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 2.0, false);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 2.2, false);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 31.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 2.0, false);
    }
    frame(lua_state, 33.0);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.7, false);
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 35.0);
    FT_MOTION_RATE(agent, 0.7);
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.4, false);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        PostureModule::init_scale(boma);
    }
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 4.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROSETTA_TICO_INSTANCE_WORK_ID_FLAG_TOGGLE_TWINKLE_EFFECT);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_impact_light"), Hash40::new("trans"), 0, 4, 2, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROSETTA_TICO_INSTANCE_WORK_ID_FLAG_TOGGLE_TWINKLE_EFFECT);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rosetta_tico_impact_light"), Hash40::new("trans"), 0, 4, 2, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnstart", 2 => effect_specialnstart_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfly", 2 => game_specialnfly_c2, 3 => game_specialnfly_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnfly", 3 => effect_specialnfly_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 2 => game_specialnend_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnend", 2 => effect_specialnend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnend", 2 => sound_specialnend_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specials", 2 => sound_specials_c2, 3 => sound_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 3 => game_speciallw_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 3 => effect_speciallw_c3, _ => acmd_stub);
}
