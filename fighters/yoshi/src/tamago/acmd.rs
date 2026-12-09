// Yoshi's egg: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// Thrown, custom 3: hitboxes and timing.
unsafe extern "C" fn game_throwed_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PostureModule::set_scale(agent.boma(), 1.4, false);
    }
}

// Burst, custom 3: hitboxes and timing.
unsafe extern "C" fn game_burst_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        PostureModule::set_scale(boma, 1.4, false);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.8, 70, 70, 0, 60, 11.0, 0.0, 0.0, 0.0, None, None, None, 3.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, -3, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Burst, custom 3: effects.
unsafe extern "C" fn effect_burst_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("yoshi_tamagonage"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.91, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.79, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let color = WorkModule::get_int64(boma, *WEAPON_YOSHI_TAMAGO_INSTANCE_WORK_ID_INT_COLOR);
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("tamago_kakera"), Hash40::new("top"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 360.0, 0.0, false, color);
        app::sv_animcmd::EFFECT_VARIATION(lua_state);
        agent.clear_lua_stack();
    }
}

// Burst, custom 3: sounds.
unsafe extern "C" fn sound_burst_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_yoshi_special_h02"));
        PLAY_SE_REMAIN(agent, Hash40::new("se_common_bomb_s"));
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_throwed", 3 => game_throwed_c3);
    config::custom_acmd!(agent, Special::Up, "effect_throwed", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_burst", 3 => game_burst_c3);
    config::custom_acmd!(agent, Special::Up, "effect_burst", 3 => effect_burst_c3);
    config::custom_acmd!(agent, Special::Up, "sound_burst", 3 => sound_burst_c3);
}
