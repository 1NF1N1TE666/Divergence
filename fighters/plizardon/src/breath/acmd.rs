use super::*;

unsafe extern "C" fn game_move_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 82, 100, 5, 0, 5.5, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_LIZARDON_FIRE, *ATTACK_REGION_NONE);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn game_move_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 45, 50, 0, 15, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 0.7, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_LIZARDON_FIRE, *ATTACK_REGION_NONE);
        AttackModule::enable_safe_pos(boma);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 58, 31, 0, 10, 5.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 0.7, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_LIZARDON_FIRE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn effect_move_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("plizardon_cannon_ball"), Hash40::new("top"), 0, 0, -2, 0, 0, 0, 0.6, true);
    }
}

unsafe extern "C" fn effect_move_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_RND(agent, Hash40::new("plizardon_kaenhousya"), Hash40::new("top"), 0, 0, 0, 10, 0, 0, 1, 0, 2, 2, 10, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("plizardon_cannon_ball"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("plizardon_breath_c2");
    agent.acmd("game_move", game_move_c2, Priority::High);
    agent.acmd("effect_move", effect_move_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("plizardon_breath_c3");
    agent.acmd("game_move", game_move_c3, Priority::High);
    agent.acmd("effect_move", effect_move_c3, Priority::High);
    agent.install();
}
