use super::*;
use super::super::rockbuster;
use config::Special;

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.5);
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_ROCKMAN_GENERATE_ARTICLE_LEAFSHIELD, false, -1);
    }
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 5.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_ROCKMAN_GENERATE_ARTICLE_LEAFSHIELD, false, -1);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_start_pink"), Hash40::new("top"), 0, 6.5, 0, 0, -0.00001, 0, 1, false);
    }
}

unsafe extern "C" fn effect_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("rockman_leafshield_start_pink"), Hash40::new("top"), 0, 6.5, 0, 0, -0.00001, 0, 1, false);
    }
}

unsafe extern "C" fn sound_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_l02"));
    }
}

unsafe extern "C" fn expression_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("fighter_msc_cmd_rockman_set_arm"), *FIGHTER_ROCKMAN_ARM_LEFT, *FIGHTER_ROCKMAN_ARMFORM_HAND, 0);
        notify_event_msc_cmd!(agent, Hash40::new("fighter_msc_cmd_rockman_set_arm"), *FIGHTER_ROCKMAN_ARM_RIGHT, *FIGHTER_ROCKMAN_ARMFORM_HAND, 0);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_attacks"), 0, false, 0x50000000);
    }
}

unsafe extern "C" fn game_speciallwshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_LW_SHOOT_WORK_ID_FLAG_REQUEST_SHOOT);
    }
}

unsafe extern "C" fn game_speciallwshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.63636);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_LW_SHOOT_WORK_ID_FLAG_REQUEST_SHOOT);
    }
}

unsafe extern "C" fn effect_speciallwshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 9, 0, 0, -45, -105, 0.8, false, 0.1);
        LAST_EFFECT_SET_COLOR(agent, 0.25, 0.8, 1);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairlwshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 9, 0, 0, -45, -105, 0.8, false, 0.1);
        LAST_EFFECT_SET_COLOR(agent, 0.25, 0.8, 1);
    }
}

unsafe extern "C" fn effect_speciallwshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 9, 0, 0, -45, -105, 0.8, false, 0.1);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.45, 0.75);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairlwshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 9, 0, 0, -45, -105, 0.8, false, 0.1);
        LAST_EFFECT_SET_COLOR(agent, 1, 0.45, 0.75);
    }
}

unsafe extern "C" fn sound_speciallwshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
    }
}

unsafe extern "C" fn expression_speciallwshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("fighter_msc_cmd_rockman_set_arm"), *FIGHTER_ROCKMAN_ARM_LEFT, *FIGHTER_ROCKMAN_ARMFORM_HAND, 0);
        notify_event_msc_cmd!(agent, Hash40::new("fighter_msc_cmd_rockman_set_arm"), *FIGHTER_ROCKMAN_ARM_RIGHT, *FIGHTER_ROCKMAN_ARMFORM_HAND, 0);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_slashss"), 6, false, 0x50000000);
    }
}

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.4);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            ArticleModule::generate_article(boma, rockbuster::HYPER_BOMB, false, -1);
        }
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_STICK_CHECK_FRAME_END);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            VarModule::on_flag(agent.battle_object, vars::rockman::status::BLADE_THROWN);
        }
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnturn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.4);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            ArticleModule::generate_article(boma, rockbuster::HYPER_BOMB, false, -1);
        }
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 18.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            VarModule::on_flag(agent.battle_object, vars::rockman::status::BLADE_THROWN);
        }
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            ArticleModule::generate_article(boma, rockbuster::SHADOW_BLADE, false, -1);
        }
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_STICK_CHECK_FRAME_END);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            VarModule::on_flag(agent.battle_object, vars::rockman::status::BLADE_THROWN);
        }
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnturn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            ArticleModule::generate_article(boma, rockbuster::SHADOW_BLADE, false, -1);
        }
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 18.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            VarModule::on_flag(agent.battle_object, vars::rockman::status::BLADE_THROWN);
        }
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 10, 2.5, 0, -60, -105, 0.87, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 1.7);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 8, 1, 0, -70, -105, 0.85, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn effect_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_metalblade_start"), Hash40::new("handl"), 0, 0, 0, 0, -0.00001, 0, 1.14, true);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, -2, 4, 0, -0.00001, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 10, 2.5, 0, -60, -105, 0.87, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 1.7);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_metalblade_start"), Hash40::new("handl"), 0, 0, 0, 0, -0.00001, 0, 1.14, true);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, -2, 4, 0, -0.00001, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 8, 1, 0, -70, -105, 0.85, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn effect_specialnturn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 10, 2.5, 0, -60, -105, 0.87, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 1.7);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairnturn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 8, 1, 0, -70, -105, 0.85, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn effect_specialnturn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_metalblade_start"), Hash40::new("handl"), 0, 0, 0, 0, -0.00001, 0, 1.14, true);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, -2, 4, 0, -0.00001, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 10, 2.5, 0, -60, -105, 0.87, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 1.7);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
}

unsafe extern "C" fn effect_specialairnturn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT_FOLLOW(agent, Hash40::new("rockman_metalblade_start"), Hash40::new("handl"), 0, 0, 0, 0, -0.00001, 0, 1.14, true);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("havel"), 0, -2, 4, 0, -0.00001, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("rockman_leafshield_arc"), Hash40::new("top"), -1, 8, 1, 0, -70, -105, 0.85, false, 0.05);
        LAST_EFFECT_SET_RATE(agent, 2);
    }
}

unsafe extern "C" fn sound_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l02"));
        }
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
        }
    }
}

unsafe extern "C" fn sound_specialnturn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l02"));
        }
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
        }
    }
}

unsafe extern "C" fn sound_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l02"));
        }
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
        }
    }
}

unsafe extern "C" fn sound_specialnturn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE) {
            PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
        }
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 19.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            ArticleModule::generate_article(boma, rockbuster::ICE_SLASHER, false, -1);
        }
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            ArticleModule::generate_article_enable(boma, *FIGHTER_ROCKMAN_GENERATE_ARTICLE_CRASHBOMB, false, -1);
        }
    }
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_start_blue"), Hash40::new("rockman_clashbomb_start_blue"), Hash40::new("top"), 0, 7, 11, 0, 0, 0, 0.8, true, *EF_FLIP_YZ);
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_fire_blue"), Hash40::new("rockman_clashbomb_fire_blue"), Hash40::new("top"), 0, 7.3, 9.8, 0, 0, 0, 1, true, *EF_FLIP_YZ);
            EFFECT(agent, Hash40::new("sys_hit_ice_s"), Hash40::new("top"), 0, 7.3, 12, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        } else {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_misfire"), Hash40::new("rockman_clashbomb_misfire"), Hash40::new("top"), 0, 7.5, 10, 0, 0, 0, 1, true, *EF_FLIP_YZ);
        }
    }
}

unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_start_blue"), Hash40::new("rockman_clashbomb_start_blue"), Hash40::new("top"), 0, 7, 11, 0, 0, 0, 0.8, true, *EF_FLIP_YZ);
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_fire_blue"), Hash40::new("rockman_clashbomb_fire_blue"), Hash40::new("top"), 0, 7.3, 9.8, 0, 0, 0, 1, true, *EF_FLIP_YZ);
            EFFECT(agent, Hash40::new("sys_hit_ice_s"), Hash40::new("top"), 0, 7.3, 12, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        } else {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_misfire"), Hash40::new("rockman_clashbomb_misfire"), Hash40::new("top"), 0, 7.5, 10, 0, 0, 0, 1, true, *EF_FLIP_YZ);
        }
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_start_purple"), Hash40::new("rockman_clashbomb_start_purple"), Hash40::new("top"), 0, 7, 11, 0, 0, 0, 0.8, true, *EF_FLIP_YZ);
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_fire_purple"), Hash40::new("rockman_clashbomb_fire_purple"), Hash40::new("top"), 0, 7.3, 9.8, 0, 0, 0, 1, true, *EF_FLIP_YZ);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_dangerwrap_bubble"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 2.4, true);
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        } else {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_misfire"), Hash40::new("rockman_clashbomb_misfire"), Hash40::new("top"), 0, 7.5, 10, 0, 0, 0, 1, true, *EF_FLIP_YZ);
        }
    }
}

unsafe extern "C" fn effect_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_start_purple"), Hash40::new("rockman_clashbomb_start_purple"), Hash40::new("top"), 0, 7, 11, 0, 0, 0, 0.8, true, *EF_FLIP_YZ);
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        if !WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB) {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_fire_purple"), Hash40::new("rockman_clashbomb_fire_purple"), Hash40::new("top"), 0, 7.3, 9.8, 0, 0, 0, 1, true, *EF_FLIP_YZ);
            EFFECT_FOLLOW(agent, Hash40::new("rockman_dangerwrap_bubble"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 2.4, true);
        } else {
            EFFECT_FOLLOW_FLIP(agent, Hash40::new("rockman_clashbomb_misfire"), Hash40::new("rockman_clashbomb_misfire"), Hash40::new("top"), 0, 7.5, 10, 0, 0, 0, 1, true, *EF_FLIP_YZ);
        }
    }
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f{x: 0.0, y: 0.1, z: 0.0});
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f{x: 0.0, y: 0.1, z: 0.0});
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f{x: 0.0, y: 0.1, z: 0.0});
    }
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::set_int(boma, 110, *FIGHTER_INSTANCE_WORK_ID_INT_NO_SPRING_FRAME);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f{x: 0.0, y: -1.0, z: 0.0});
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f{x: 0.0, y: -0.2, z: 0.0});
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhisquat_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("rockman_wind"), Hash40::new("top"), 0, 0, 0, -90, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn sound_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_l03"));
    }
}

unsafe extern "C" fn sound_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_rockman_special_h04"));
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnturn", 2 => game_specialnturn_c2, 3 => game_specialnturn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnturn", 2 => game_specialnturn_c2, 3 => game_specialnturn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 2 => effect_specialn_c2, 3 => effect_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 2 => effect_specialairn_c2, 3 => effect_specialairn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnturn", 2 => effect_specialnturn_c2, 3 => effect_specialnturn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnturn", 2 => effect_specialairnturn_c2, 3 => effect_specialairnturn_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialn", 2 => sound_specialn_c2, 3 => sound_specialn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairn", 2 => sound_specialn_c2, 3 => sound_specialn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnturn", 2 => sound_specialnturn_c2, 3 => sound_specialnturn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnturn", 2 => sound_specialnturn_c2, 3 => sound_specialnturn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhisquat", 2 => game_specialhisquat_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialhi_c2, 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 2 => sound_specialhi_c2, 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 2 => sound_specialhi_c2, 3 => sound_specialhi_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_specialairlw_c2, 3 => effect_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "expression_speciallw", 3 => expression_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlw", 3 => expression_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwshoot", 2 => game_speciallwshoot_c2, 3 => game_speciallwshoot_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwshoot", 2 => game_speciallwshoot_c2, 3 => game_speciallwshoot_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwshoot", 2 => effect_speciallwshoot_c2, 3 => effect_speciallwshoot_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwshoot", 2 => effect_specialairlwshoot_c2, 3 => effect_specialairlwshoot_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwshoot", 2 => sound_speciallwshoot_c2, 3 => sound_speciallwshoot_c2);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwshoot", 2 => sound_speciallwshoot_c2, 3 => sound_speciallwshoot_c2);
    config::custom_acmd!(agent, Special::Down, "expression_speciallwshoot", 2 => expression_speciallwshoot_c2, 3 => expression_speciallwshoot_c2);
    config::custom_acmd!(agent, Special::Down, "expression_specialairlwshoot", 2 => expression_speciallwshoot_c2, 3 => expression_speciallwshoot_c2);
}
