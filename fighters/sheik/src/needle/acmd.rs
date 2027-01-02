use super::*;

unsafe extern "C" fn effect_jump(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sheik_shikomibari"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_move(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_sheik_special_n02"));
    }
}

unsafe extern "C" fn effect_stay(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if WorkModule::get_int64(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) == 1 {
            if is_excute(agent) {
                EFFECT(agent, Hash40::new("sys_erace_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.27, 0, 0, 0, 0, 0, 0, false);
            }
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_move_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.7, 60, 167, 0, 0, 1.5, 0.0, 0.0, 0.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 1.1);
    }
}

unsafe extern "C" fn effect_move_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sheik_shikomibari_wl"), Hash40::new("needle"), 0, 0, 0, 0, 0, 0, 1.4, true);
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sheik_shikomibari"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn game_move_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.8, 60, 177, 0, 6, 1.5, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_move_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sheik_shikomibari_wl"), Hash40::new("needle"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 3.0);
    }
}

pub fn install() {
    let agent = &mut config::agent("sheik_needle_penetrating");
    agent.acmd("game_move", game_move_c2, Priority::High);
    agent.acmd("effect_move", effect_move_c2, Priority::High);
    agent.acmd("effect_jump", effect_jump, Priority::High);
    agent.acmd("sound_move", sound_move, Priority::High);
    agent.acmd("effect_stay", effect_stay, Priority::High);
    agent.install();

    let agent = &mut config::agent("sheik_needle_paralyzing");
    agent.acmd("game_move", game_move_c3, Priority::High);
    agent.acmd("effect_move", effect_move_c3, Priority::High);
    agent.acmd("effect_jump", effect_jump, Priority::High);
    agent.acmd("sound_move", sound_move, Priority::High);
    agent.acmd("effect_stay", effect_stay, Priority::High);
    agent.install();
}
