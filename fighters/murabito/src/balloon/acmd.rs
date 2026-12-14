// Villager's balloon: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// Idle, custom 2: hitboxes and timing.
unsafe extern "C" fn game_wait_c2(agent: &mut L2CAgentBase) {
    set_scale(agent, 1.1);
}

// Burst, custom 2: hitboxes and timing.
unsafe extern "C" fn game_burst_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.1);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_nohitl"), 0, false, 0x50000000);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) && super::lead_burst(boma) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 60, 80, 0, 70, 4.0, 0.0, 15.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 50, 70, 0, 55, 11.5, 0.0, 15.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

// Burst, custom 2: effects.
unsafe extern "C" fn effect_burst_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    let boma = agent.boma();
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let r = WorkModule::get_float(boma, *WEAPON_MURABITO_BALLOON_INSTANCE_WORK_ID_FLOAT_TEAM_COLOR_R);
        let g = WorkModule::get_float(boma, *WEAPON_MURABITO_BALLOON_INSTANCE_WORK_ID_FLOAT_TEAM_COLOR_G);
        let b = WorkModule::get_float(boma, *WEAPON_MURABITO_BALLOON_INSTANCE_WORK_ID_FLOAT_TEAM_COLOR_B);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 15, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("murabito_balloon_piece"), Hash40::new("top"), 0, 15, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_COLOR(agent, r, g, b);
        if super::lead_burst(boma) {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 15, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 360, true);
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 15, 0, 0, 0, 45, 1.6, 0, 0, 0, 0, 0, 360, true);
            LAST_EFFECT_SET_COLOR(agent, 1.0, 0.15, 0.15);
        }
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_S);
    }
}

// Burst, custom 2: sounds.
unsafe extern "C" fn sound_burst_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_h01"));
        PLAY_SE(agent, Hash40::new("se_common_bomb_s"));
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_wait", 2 => game_wait_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_burst", 2 => game_burst_c2);
    config::custom_acmd!(agent, Special::Up, "effect_burst", 2 => effect_burst_c2);
    config::custom_acmd!(agent, Special::Up, "sound_burst", 2 => sound_burst_c2);
}
