use super::*;

unsafe extern "C" fn effect_readyl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 13.3, 0.74, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 13.3, -0.78, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 15.66, 0.42, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 15.66, -0.5, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 16.92, 0.26, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 16.92, -1.29, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 10.9, 0.85, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 10.9, -0.64, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 14.17, 0.4, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 14.16, -1.36, 0, 0, 0, 1, true);
        }
    }
}

unsafe extern "C" fn sound_readyl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 14.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 9.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
}

unsafe extern "C" fn effect_readyl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 278.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 13.3, 0.74, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 13.3, -0.78, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 334.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 15.66, 0.42, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 15.66, -0.5, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 222.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 16.92, 0.26, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("gunman"), 0.5, 16.92, -1.29, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 250.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 10.9, 0.85, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 10.9, -0.64, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 169.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 14.17, 0.4, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), 0.5, 14.16, -1.36, 0, 0, 0, 1, true);
        }
    }
}

unsafe extern "C" fn sound_readyl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 293.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 353.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 233.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 263.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 173.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
}

unsafe extern "C" fn effect_readyr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 13.3, 0.74, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 13.3, -0.78, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 15.66, 0.42, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 15.66, -0.5, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 16.92, 0.26, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 16.92, -1.29, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 10.9, 0.85, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 10.9, -0.64, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 14.17, 0.4, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 14.16, -1.36, 0, 0, 0, 1, true);
        }
    }
}

unsafe extern "C" fn sound_readyr_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 11.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 14.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 7.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 9.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
}

unsafe extern "C" fn effect_readyr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 278.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 13.3, 0.74, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 13.3, -0.78, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 334.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 15.66, 0.42, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 15.66, -0.5, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 222.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 16.92, 0.26, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 16.92, -1.29, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 250.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 10.9, 0.85, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 10.9, -0.64, 0, 0, 0, 1, true);
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 169.0);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 14.17, 0.4, 0, 0, 0, 1, true);
            EFFECT_FOLLOW(agent, Hash40::new("duckhunt_wildegunman_light"), Hash40::new("top"), -0.5, 14.16, -1.36, 0, 0, 0, 1, true);
        }
    }
}

unsafe extern "C" fn sound_readyr_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 0 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 293.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 1 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 353.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 2 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 233.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 3 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 263.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
    if WorkModule::get_int64(boma, *WEAPON_DUCKHUNT_GUNMAN_INSTANCE_WORK_ID_KIND) == 4 {
        frame(lua_state, 3.0);
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_duckhunt_special_l02"));
        }
        frame(lua_state, 173.0);
        if is_excute(agent) {
            PLAY_STATUS(agent, Hash40::new("se_duckhunt_special_l09"));
        }
    }
}

unsafe extern "C" fn game_readyl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ModelModule::set_scale(boma, 1.6);
    }
}

pub fn install_c2(agent: &mut Agent) {
    agent.acmd("effect_readyl", effect_readyl_c2, Priority::High);
    agent.acmd("sound_readyl", sound_readyl_c2, Priority::High);
    agent.acmd("effect_readyr", effect_readyr_c2, Priority::High);
    agent.acmd("sound_readyr", sound_readyr_c2, Priority::High);
}

pub fn install_c3(agent: &mut Agent) {
    agent.acmd("effect_readyl", effect_readyl_c3, Priority::High);
    agent.acmd("sound_readyl", sound_readyl_c3, Priority::High);
    agent.acmd("effect_readyr", effect_readyr_c3, Priority::High);
    agent.acmd("sound_readyr", sound_readyr_c3, Priority::High);
    agent.acmd("game_readyl", game_readyl_c3, Priority::High);
    agent.acmd("game_readyr", game_readyl_c3, Priority::High);
}
