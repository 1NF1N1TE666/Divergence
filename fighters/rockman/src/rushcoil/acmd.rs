use super::*;

unsafe extern "C" fn game_tornado(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AreaModule::enable_area(boma, *WEAPON_ROCKMAN_RUSHCOIL_AREA_KIND_SPRING, false, -1);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 75, 100, 0, 80, 7.5, 0.0, 0.0, 0.0, Some(0.0), Some(55.0), Some(0.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 1.0, 105, 100, 90, 0, 2.0, 0.0, 4.0, 1.5, Some(0.0), Some(50.0), Some(7.5), 0.3, 1.3, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 0, Hash40::new("top"), 1.0, 105, 100, 90, 0, 2.0, 0.0, 4.0, -1.5, Some(0.0), Some(50.0), Some(-7.5), 0.3, 1.3, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 8, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn effect_tornado(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_wind"), Hash40::new("top"), 0, 0, 0, -90, 0, 0, 1.2, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_wind"), Hash40::new("top"), 0, 18, 0, -90, 0, 0, 1.35, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_wind"), Hash40::new("top"), 0, 36, 0, -90, 0, 0, 1.5, true);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn game_exit(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROCKMAN_RUSHCOIL_INSTANCE_WORK_ID_FLAG_EXIT);
    }
}

unsafe extern "C" fn game_exit_beat(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *WEAPON_ROCKMAN_RUSHCOIL_INSTANCE_WORK_ID_FLAG_EXIT);
    }
}

unsafe extern "C" fn effect_exit(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rockman_rushcoil_exit"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_exit_beat(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rockman_rushcoil_exit"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_exit(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_h04"));
    }
}

unsafe extern "C" fn effect_beat(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 3, 0, 0, 0, 0, 0.4, true);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
}

pub fn install_tornado(agent: &mut Agent) {
    agent.acmd("game_wait", game_tornado, Priority::Low);
    agent.acmd("effect_wait", effect_tornado, Priority::Low);
    agent.acmd("sound_wait", acmd_stub, Priority::Low);
    agent.acmd("game_fall", game_tornado, Priority::Low);
    agent.acmd("effect_fall", effect_tornado, Priority::Low);
    agent.acmd("sound_fall", acmd_stub, Priority::Low);
    agent.acmd("game_landing", game_tornado, Priority::Low);
    agent.acmd("effect_landing", effect_tornado, Priority::Low);
    agent.acmd("sound_landing", acmd_stub, Priority::Low);
    agent.acmd("game_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("effect_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("sound_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("game_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("effect_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("sound_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("game_coil", acmd_stub, Priority::Low);
    agent.acmd("effect_coil", acmd_stub, Priority::Low);
    agent.acmd("sound_coil", acmd_stub, Priority::Low);
    agent.acmd("game_coilair", acmd_stub, Priority::Low);
    agent.acmd("effect_coilair", acmd_stub, Priority::Low);
    agent.acmd("sound_coilair", acmd_stub, Priority::Low);
    agent.acmd("game_exit", game_exit, Priority::Low);
    agent.acmd("effect_exit", effect_exit, Priority::Low);
    agent.acmd("sound_exit", sound_exit, Priority::Low);
    agent.acmd("game_exitair", game_exit, Priority::Low);
    agent.acmd("effect_exitair", effect_exit, Priority::Low);
    agent.acmd("sound_exitair", sound_exit, Priority::Low);
}

pub fn install_beat(agent: &mut Agent) {
    agent.acmd("game_wait", acmd_stub, Priority::Low);
    agent.acmd("effect_wait", effect_beat, Priority::Low);
    agent.acmd("sound_wait", acmd_stub, Priority::Low);
    agent.acmd("game_fall", acmd_stub, Priority::Low);
    agent.acmd("effect_fall", effect_beat, Priority::Low);
    agent.acmd("sound_fall", acmd_stub, Priority::Low);
    agent.acmd("game_landing", acmd_stub, Priority::Low);
    agent.acmd("effect_landing", effect_beat, Priority::Low);
    agent.acmd("sound_landing", acmd_stub, Priority::Low);
    agent.acmd("game_fly", acmd_stub, Priority::Low);
    agent.acmd("effect_fly", effect_beat, Priority::Low);
    agent.acmd("sound_fly", acmd_stub, Priority::Low);
    agent.acmd("game_flyend", acmd_stub, Priority::Low);
    agent.acmd("effect_flyend", effect_beat, Priority::Low);
    agent.acmd("sound_flyend", acmd_stub, Priority::Low);
    agent.acmd("game_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("effect_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("sound_coilsquat", acmd_stub, Priority::Low);
    agent.acmd("game_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("effect_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("sound_coilairsquat", acmd_stub, Priority::Low);
    agent.acmd("game_coil", acmd_stub, Priority::Low);
    agent.acmd("effect_coil", acmd_stub, Priority::Low);
    agent.acmd("sound_coil", acmd_stub, Priority::Low);
    agent.acmd("game_coilair", acmd_stub, Priority::Low);
    agent.acmd("effect_coilair", acmd_stub, Priority::Low);
    agent.acmd("sound_coilair", acmd_stub, Priority::Low);
    agent.acmd("game_exit", game_exit_beat, Priority::Low);
    agent.acmd("effect_exit", effect_exit_beat, Priority::Low);
    agent.acmd("sound_exit", sound_exit, Priority::Low);
    agent.acmd("game_exitair", game_exit_beat, Priority::Low);
    agent.acmd("effect_exitair", effect_exit_beat, Priority::Low);
    agent.acmd("sound_exitair", sound_exit, Priority::Low);
}
