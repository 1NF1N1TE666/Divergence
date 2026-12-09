// Yoshi's Star Drop star: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// Moving, custom 2: hitboxes and timing.
unsafe extern "C" fn game_move_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 40, 50, 0, 50, 8.0, 0.0, 0.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 6, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::set_power(boma, 0, 6.0, false);
        AttackModule::set_size(boma, 0, 6.0);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        AttackModule::set_power(boma, 0, 4.0, false);
        AttackModule::set_size(boma, 0, 4.0);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_YOSHI_STAR_STATUS_WORK_FLAG_REMOVE);
    }
}

// Moving, custom 2: effects.
unsafe extern "C" fn effect_move_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("yoshi_hipdrop_star"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2, true);
        LAST_EFFECT_SET_RATE(agent, 0.6);
    }
}

// Moving, custom 3: hitboxes and timing.
unsafe extern "C" fn game_move_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(agent.boma(), *WEAPON_YOSHI_STAR_STATUS_WORK_FLAG_REMOVE);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_move", 2 => game_move_c2, 3 => game_move_c3);
    config::custom_acmd!(agent, Special::Down, "effect_move", 2 => effect_move_c2, 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "sound_move", 3 => acmd_stub, _ => acmd_stub);
}
