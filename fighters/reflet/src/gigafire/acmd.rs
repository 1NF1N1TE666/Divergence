use super::*;

unsafe extern "C" fn game_shoot0_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 0, 0, 0, 0, 1.8, 0.0, 0.0, 0.0, None, None, None, 1.0, 0.8, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0.0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
    }
}

unsafe extern "C" fn game_rise_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 361, 96, 0, 50, 3.0, 0.0, 0.0, 0.0, None, None, None, 0.5, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -4.0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
        AttackModule::set_size(boma, 0, 18.0);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 3.0, 0.05, 1000.0, 1.0, 0.0, 0.0, 35.0, 60.0);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(agent.lua_state_agent);
    }
    frame(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_rise_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_rise_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_bomb_l"));
    }
}

unsafe extern "C" fn game_rise_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 67, 0, 75, 5.0, 0.0, 6.0, 0.0, Some(0.0), Some(1.0), Some(0.0), 0.5, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -3.5, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1.0, 0.05, 200.0, 1.0, 0.0, 6.0, 12.0, 60.0);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(agent.lua_state_agent);
    }
    frame(agent.lua_state_agent, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 67, 0, 75, 6.0, 0.0, 15.0, 0.0, Some(0.0), Some(1.0), Some(0.0), 0.5, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -3.5, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
    }
    frame(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 67, 0, 75, 7.0, 0.0, 24.0, 0.0, Some(0.0), Some(1.0), Some(0.0), 0.5, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -3.5, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1.0, 0.05, 200.0, 1.0, 0.0, 15.0, 28.0, 60.0);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(agent.lua_state_agent);
    }
}

unsafe extern "C" fn effect_rise_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("reflet_gigafire_firepillar"), Hash40::new("top"), -1e-05, 0, 0, 0, 0, 0, 1.35, true);
        LAST_EFFECT_SET_RATE(agent, 1.3);
    }
}

unsafe extern "C" fn game_burn_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 67, 0, 75, 7.0, 0.0, 24.0, 0.0, Some(0.0), Some(1.0), Some(0.0), 0.5, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -3.5, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1.0, 0.05, 200.0, 0.8, 0.0, 15.0, 28.0, 60.0);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(agent.lua_state_agent);
    }
}

unsafe extern "C" fn game_vanish_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

pub fn install() {
    let agent = &mut config::agent("reflet_gigafire_c2");
    agent.acmd("game_rise", game_rise_c2, Priority::High);
    agent.acmd("effect_rise", effect_rise_c2, Priority::High);
    agent.acmd("sound_rise", sound_rise_c2, Priority::High);
    agent.acmd("game_burn", acmd_stub, Priority::High);
    agent.acmd("game_vanish", game_vanish_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("reflet_gigafire_c3");
    agent.acmd("game_shoot0", game_shoot0_c3, Priority::High);
    agent.acmd("game_rise", game_rise_c3, Priority::High);
    agent.acmd("effect_rise", effect_rise_c3, Priority::High);
    agent.acmd("game_burn", game_burn_c3, Priority::High);
    agent.acmd("game_vanish", game_vanish_c2, Priority::High);
    agent.install();
}
