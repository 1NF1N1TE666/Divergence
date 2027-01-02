use super::*;

unsafe extern "C" fn game_explosion_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_explosion"), 0, true, 0x50000000);
        ATTACK(agent, 0, 0, Hash40::new("top"), 20.0, 70, 70, 0, 50, 20.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1, 0.02, 1000, 1, 0, 0, 30);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
    }
}

unsafe extern "C" fn effect_explosion_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("diddy_bjet_break"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet"), Hash40::new("rot"), 4.5, -2.5, 0, 0, 90, 90, 1.7, true);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet"), Hash40::new("rot"), -4.5, -2.5, 0, 0, 90, 90, 1.7, true);
    }
}

unsafe extern "C" fn game_explosion_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_explosion"), 0, true, 0x50000000);
        ATTACK(agent, 0, 0, Hash40::new("top"), 17.0, 60, 70, 0, 55, 14.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 11.0, 60, 65, 0, 51, 26.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        agent.clear_lua_stack();
        lua_args!(agent, 0, 1, 0.02, 1000, 1, 0, 0, 30);
        smash::app::sv_animcmd::AREA_WIND_2ND_RAD(lua_state);
    }
}

unsafe extern "C" fn effect_explosion_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("diddy_bjet_break"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn effect_fly_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_blue"), Hash40::new("rot"), 4.5, -2.5, 0, 0, 90, 90, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_blue"), Hash40::new("rot"), -4.5, -2.5, 0, 0, 90, 90, 1, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("diddy_barreljet_attack");
    agent.acmd("game_explosion", game_explosion_c2, Priority::High);
    agent.acmd("effect_explosion", effect_explosion_c2, Priority::High);
    agent.acmd("effect_fly", effect_fly_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("diddy_barreljet_kaboom");
    agent.acmd("game_explosion", game_explosion_c3, Priority::High);
    agent.acmd("effect_explosion", effect_explosion_c3, Priority::High);
    agent.acmd("effect_fly", effect_fly_c3, Priority::High);
    agent.install();
}
