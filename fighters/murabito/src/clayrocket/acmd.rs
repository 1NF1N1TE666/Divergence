use super::*;

unsafe fn burst_box(agent: &mut L2CAgentBase, damage: f32, angle: u64, kbg: i32, bkb: i32, size: f32, y: f32, hitlag: f32, wind: f32) {
    let boma = agent.boma();
    VisibilityModule::set_whole(boma, false);
    ATTACK(agent, 0, 0, Hash40::new("top"), damage, angle, kbg, 0, bkb, size, 0.0, y, 0.0, None, None, None, hitlag, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, -6, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    AREA_WIND_2ND_RAD(agent, 0, 1, 0.02, 1000, 1, 0, 0, wind);
}

unsafe extern "C" fn game_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 65, 25, 0, 109, 3.3, 0.0, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, 0 > 0, -3.5, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 8.0);
        AttackModule::set_size(boma, 0, 5.0);
    }
    loop {
        if is_excute(agent) {
            StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
            KineticModule::add_speed(boma, &Vector3f { x: 0.0, y: 0.1, z: 0.0 });
        }
        wait(lua_state, 1.0);
    }
}

unsafe extern "C" fn game_fly_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.3);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.5, 32, 100, 55, 0, 3.0, 0.0, 0.0, 0.0, None, None, None, 0.8, 1.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, 55 > 0, -3.5, 0.0, 15, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_fly_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("murabito_clayrocket_jet"), Hash40::new("top"), 0, -4, 0, 0, 0, 0, 0.8, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -8, -2.5, 0, 0, -90, -90, 0.9, 0, 0, 0, 0, 0, 0, true);
        }
    } else {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 8, -2.5, 0, 180, 90, -90, 0.9, 0, 0, 0, 0, 0, 0, true);
        }
    }
    for _ in 0..2 {
        wait(lua_state, 5.0);
        if WorkModule::is_flag(boma, *WEAPON_MURABITO_CLAYROCKET_INSTANCE_WORK_ID_FLAG_GROUND) {
            if PostureModule::lr(boma) < 0.0 {
                if is_excute(agent) {
                    FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -5, 0, 0, 180, -90, 90, 0.7, 0, 0, 0, 0, 0, 0, true);
                }
            } else {
                if is_excute(agent) {
                    FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 5, 0, 0, 180, 90, -90, 0.7, 0, 0, 0, 0, 0, 0, true);
                }
            }
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("murabito_clayrocket_jet"), true, true);
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("murabito_clayrocket_jet"), Hash40::new("top"), 0, -5.5, 0, 0, 0, 0, 1.5, true);
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("murabito_clayrocket_smoke"), Hash40::new("top"), 0, -5.5, 0, 0, 0, 0, 1.2, true);
    }
}

unsafe extern "C" fn effect_fly_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("murabito_clayrocket_jet"), Hash40::new("top"), 0, -5.5, 0, 0, 0, 0, 1.15, true);
        EffectModule::enable_sync_init_pos_last(boma);
        FLASH(agent, 1, 0.35, 0.1, 0.45);
    }
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -8, -2.5, 0, 0, -90, -90, 0.9, 0, 0, 0, 0, 0, 0, true);
        }
    } else {
        if is_excute(agent) {
            LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 8, -2.5, 0, 180, 90, -90, 0.9, 0, 0, 0, 0, 0, 0, true);
        }
    }
    loop {
        wait(lua_state, 5.0);
        if WorkModule::is_flag(boma, *WEAPON_MURABITO_CLAYROCKET_INSTANCE_WORK_ID_FLAG_GROUND) {
            if PostureModule::lr(boma) < 0.0 {
                if is_excute(agent) {
                    FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -5, 0, 0, 180, -90, 90, 1, 0, 0, 0, 0, 0, 0, true);
                }
            } else {
                if is_excute(agent) {
                    FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 5, 0, 0, 180, 90, -90, 1, 0, 0, 0, 0, 0, 0, true);
                }
            }
        }
    }
}

unsafe extern "C" fn sound_fly_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_murabito_special_s01"));
        PLAY_STATUS(agent, Hash40::new("se_murabito_special_c3_s01"));
    }
}

unsafe extern "C" fn effect_fall_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("murabito_clayrocket_jet"), Hash40::new("top"), 0, -5.5, 0, 0, 0, 0, 1.5, true);
    }
    config::vanilla_acmd(agent, "effect_fall");
}

unsafe extern "C" fn game_fall_c3(agent: &mut L2CAgentBase) {
    set_scale(agent, 1.3);
    config::vanilla_acmd(agent, "game_fall");
}

unsafe extern "C" fn game_scale_c3(agent: &mut L2CAgentBase) {
    set_scale(agent, 1.3);
}

unsafe extern "C" fn effect_ride_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_erase_smoke"), Hash40::new("top"), 0, -4, 0, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_burst_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        burst_box(agent, 14.0, 75, 90, 65, 14.0, 0.0, 0.8, 30.0);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe extern "C" fn game_burst_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.3);
    if is_excute(agent) {
        burst_box(agent, 6.0, 60, 63, 130, 11.0, 0.0, 0.8, 25.0);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe extern "C" fn game_lodgedburst_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        burst_box(agent, 12.0, 68, 90, 65, 6.5, 3.1, 1.0, 30.0);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe extern "C" fn game_lodgedburst_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.3);
    if is_excute(agent) {
        burst_box(agent, 5.0, 60, 81, 65, 6.5, 3.1, 1.0, 25.0);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

unsafe fn bomb(agent: &mut L2CAgentBase, rot: f32, scale: f32) {
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_S);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 0, 0, 0, 0, rot, scale, 0, 0, 0, 0, 0, 0, true);
        EFFECT_DETACH_KIND(agent, Hash40::new("murabito_clayrocket_jet"), 10);
    }
}

unsafe extern "C" fn effect_burst_c2(agent: &mut L2CAgentBase) {
    bomb(agent, 0.0, 1.0);
}

unsafe extern "C" fn effect_burst_c3(agent: &mut L2CAgentBase) {
    bomb(agent, 90.0, 0.7);
}

unsafe extern "C" fn sound_burst_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_murabito_special_c3_s01"));
        PLAY_SE_REMAIN(agent, Hash40::new("se_murabito_special_s04"));
    }
}

unsafe extern "C" fn sound_lodgedburst_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_murabito_special_c3_s01"));
        STOP_SE(agent, Hash40::new_raw(0x17fcaeaeb4));
        PLAY_SE_REMAIN(agent, Hash40::new("se_murabito_special_s04"));
    }
}

pub fn install() {
    let agent = &mut config::agent("murabito_clayrocket_c2");
    agent.acmd("game_fly", game_fly_c2, Priority::High);
    agent.acmd("effect_fly", effect_fly_c2, Priority::High);
    agent.acmd("effect_fall", effect_fall_c2, Priority::High);
    agent.acmd("effect_ride", effect_ride_c2, Priority::High);
    agent.acmd("game_burst", game_burst_c2, Priority::High);
    agent.acmd("effect_burst", effect_burst_c2, Priority::High);
    agent.acmd("game_lodgedburst", game_lodgedburst_c2, Priority::High);
    agent.acmd("effect_lodgedburst", effect_burst_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("murabito_clayrocket_c3");
    agent.acmd("game_fly", game_fly_c3, Priority::High);
    agent.acmd("effect_fly", effect_fly_c3, Priority::High);
    agent.acmd("sound_fly", sound_fly_c3, Priority::High);
    agent.acmd("game_fall", game_fall_c3, Priority::High);
    agent.acmd("game_ride", game_scale_c3, Priority::High);
    agent.acmd("game_lodged", game_scale_c3, Priority::High);
    agent.acmd("effect_ride", effect_ride_c2, Priority::High);
    agent.acmd("game_burst", game_burst_c3, Priority::High);
    agent.acmd("effect_burst", effect_burst_c3, Priority::High);
    agent.acmd("sound_burst", sound_burst_c3, Priority::High);
    agent.acmd("game_lodgedburst", game_lodgedburst_c3, Priority::High);
    agent.acmd("effect_lodgedburst", effect_burst_c3, Priority::High);
    agent.acmd("sound_lodgedburst", sound_lodgedburst_c3, Priority::High);
    agent.install();
}
