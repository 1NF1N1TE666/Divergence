use super::*;
use config::Special;

unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_N_FLAG_SHOOT);
        ArticleModule::generate_article(boma, *FIGHTER_SZEROSUIT_GENERATE_ARTICLE_PARALYZER_BULLET, false, -1);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_N_FLAG_SHOOT);
        ArticleModule::generate_article(boma, *FIGHTER_SZEROSUIT_GENERATE_ARTICLE_PARALYZER_BULLET, false, -1);
    }
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 10.0);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_N_FLAG_SHOOT);
        ArticleModule::generate_article(boma, *FIGHTER_SZEROSUIT_GENERATE_ARTICLE_PARALYZER_BULLET, false, -1);
    }
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 2.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, -0.6, 0.3, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 10.0);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshooth_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshooth_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.3);
}

unsafe extern "C" fn game_specialnstart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 0.5);
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnlanding_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_N_FLAG_SHOOT);
        ArticleModule::generate_article(boma, *FIGHTER_SZEROSUIT_GENERATE_ARTICLE_PARALYZER_BULLET, false, -1);
    }
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.35);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshoot_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_N_FLAG_SHOOT);
        ArticleModule::generate_article(boma, *FIGHTER_SZEROSUIT_GENERATE_ARTICLE_PARALYZER_BULLET, false, -1);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshooth_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.75);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnshooth_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.1);
    frame(lua_state, 21.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnstart_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 2.5);
}

unsafe extern "C" fn game_specialnstart_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("szerosuit_blaster_shot"), Hash40::new("top"), 0, 9, 13.0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnshoot_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("szerosuit_blaster_shot"), Hash40::new("top"), 0, 9, 7.0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, false);
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szerosuit_net_spark"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1.0, true);
    }
}

unsafe extern "C" fn effect_specialairnshoot_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("szerosuit_blaster_shot"), Hash40::new("top"), 0, 14, 13, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialairnshoot_c3(agent: &mut L2CAgentBase) {
    effect_specialairnshoot_c2(agent);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szerosuit_net_spark"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1.0, true);
    }
}

unsafe fn effect_shooth(agent: &mut L2CAgentBase, air: bool, sizes: [f32; 3], zs: [f32; 2], net: bool) {
    let lua_state = agent.lua_state_agent;
    let shot = "szerosuit_blaster_shot";
    for (i, f) in [1.0, 7.0, 13.0].iter().enumerate() {
        frame(lua_state, *f);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new(if net { "szero_pl_hold" } else { "szerosuit_pl_hold_green" }), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, sizes[i], true);
            if net {
                EFFECT_FOLLOW(agent, Hash40::new("szerosuit_net_spark"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 0.6 + 0.2 * i as f32, true);
            }
            if !air && i != 1 {
                FOOT_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), if i == 0 { 12.0 } else { 7.5 }, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
            }
        }
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        if net {
            EFFECT_FOLLOW(agent, Hash40::new("szerosuit_net_spark"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1.3, true);
        }
        if !air {
            EFFECT_FOLLOW(agent, Hash40::new("szero_muzzule_flash"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
            EFFECT(agent, Hash40::new(shot), Hash40::new("top"), 0, 10, zs[0], 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        } else {
            EFFECT(agent, Hash40::new(shot), Hash40::new("top"), 0, 14, zs[0], 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        }
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new(shot), Hash40::new("top"), 0, if air { 14.0 } else { 10.0 }, zs[1], 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialnshooth_c2(agent: &mut L2CAgentBase) {
    effect_shooth(agent, false, [1.0, 1.2, 1.4], [10.0, 5.0], false);
}

unsafe extern "C" fn effect_specialairnshooth_c2(agent: &mut L2CAgentBase) {
    effect_shooth(agent, true, [1.0, 1.2, 1.4], [10.0, 5.0], false);
}

unsafe extern "C" fn effect_specialnshooth_c3(agent: &mut L2CAgentBase) {
    effect_shooth(agent, false, [2.0, 2.2, 2.4], [7.0, 3.0], true);
}

unsafe extern "C" fn effect_specialairnshooth_c3(agent: &mut L2CAgentBase) {
    effect_shooth(agent, true, [2.0, 2.2, 2.4], [7.0, 3.0], true);
}

unsafe extern "C" fn effect_specialnshoot_c4(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("szero_pl_shot"), Hash40::new("top"), 0, 9.7, 8, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.53, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnshooth_c4(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
        FOOT_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 12, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
        FOOT_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), 7.5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_muzzule_flash"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("szero_pl_shot"), Hash40::new("top"), 0, 9.7, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnshoot_c5(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("szero_pl_shot"), Hash40::new("top"), 0, 9.7, 8, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialnshooth_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_pl_hold"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_muzzule_flash"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("haver"), 0, 1.3, 3, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("szero_pl_shot"), Hash40::new("top"), 0, 9.7, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.2);
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.83, 0, 0, 0, 0, 0, 0, false);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3, 4 => game_specialnshoot_c4, 5 => game_specialnshoot_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialnshoot_c2, 3 => game_specialairnshoot_c3, 4 => game_specialnshoot_c4, 5 => game_specialnshoot_c5);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshooth", 2 => game_specialnshooth_c2, 3 => game_specialnshooth_c3, 4 => game_specialnshooth_c4, 5 => game_specialnshooth_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshooth", 2 => game_specialnshooth_c2, 3 => game_specialnshooth_c3, 4 => game_specialnshooth_c4, 5 => game_specialnshooth_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3, 4 => game_specialnstart_c4, 5 => game_specialnstart_c5, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnlanding", 3 => game_specialnlanding_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshoot", 2 => effect_specialnshoot_c2, 3 => effect_specialnshoot_c3, 4 => effect_specialnshoot_c4, 5 => effect_specialnshoot_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshoot", 2 => effect_specialairnshoot_c2, 3 => effect_specialairnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshooth", 2 => effect_specialnshooth_c2, 3 => effect_specialnshooth_c3, 4 => effect_specialnshooth_c4, 5 => effect_specialnshooth_c5);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshooth", 2 => effect_specialairnshooth_c2, 3 => effect_specialairnshooth_c3);
}
