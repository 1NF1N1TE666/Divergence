use super::*;
use super::super::status::special_s;

// claude code: Reflect Barrier's board runs Sm4sh's shoot scripts: a later, longer push (F4-30, Sm4sh's
// angle and knockback; same span as Ultimate's box) and the warning flash 10 frames before its 60 frame
// life ends (Sm4sh's MirrorAlarm, spawned by its status code at an unknown frame; stand-in
// palutena_counter_flash). Counter's boards keep Ultimate's

// shoot game script: Reflect Barrier's board, Sm4sh's push
unsafe extern "C" fn game_shoot_barrier(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 50, 130, 35, 0, 3.5, 0.0, 10.0, 0.0, Some(0.0), Some(-6.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, true, 0, 0.0, 8, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_ITEM, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// shoot effects: Reflect Barrier's board
unsafe extern "C" fn effect_shoot_barrier(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 50.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("palutena_counter_flash"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 1, true);
    }
}

// shoot game script: Reflect Barrier's on its board, vanilla on Counter's
unsafe extern "C" fn game_shoot(agent: &mut L2CAgentBase) {
    if special_s::is_barrier_board(agent.module_accessor) {
        game_shoot_barrier(agent);
    } else {
        config::vanilla_acmd(agent, "game_shoot");
    }
}

// shoot effects: Reflect Barrier's on its board only
unsafe extern "C" fn effect_shoot(agent: &mut L2CAgentBase) {
    if special_s::is_barrier_board(agent.module_accessor) {
        effect_shoot_barrier(agent);
    }
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.acmd("game_shoot", game_shoot, Priority::High);
    agent.acmd("effect_shoot", effect_shoot, Priority::High);
}
