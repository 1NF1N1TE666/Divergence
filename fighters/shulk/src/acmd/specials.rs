use super::*;


unsafe extern "C" fn effect_specialnbuster_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.329, 0.294, 1.0);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("swordr"), 0, 0, 0, 0, 0, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.608, 0.392, 1.0);
    }
}

unsafe extern "C" fn effect_specialnbuster_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 0.549, 0.392, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.7);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("swordr"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.608, 0.392, 1.0);
    }
}

unsafe extern "C" fn effect_specialnjump_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.439, 1.0, 0.392);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.541, 1.0, 0.51);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.541, 1.0, 0.51);
    }
}

unsafe extern "C" fn effect_specialnjump_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 0.588, 1.0, 0.549);
        LAST_EFFECT_SET_RATE(agent, 0.7);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.541, 1.0, 0.51);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.541, 1.0, 0.51);
    }
}

unsafe extern "C" fn effect_specialnshield_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.961, 1.0, 0.616);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.984, 0.733);
    }
}

unsafe extern "C" fn effect_specialnshield_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 0.98, 1.0, 0.686);
        LAST_EFFECT_SET_RATE(agent, 0.7);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.984, 0.733);
    }
}

unsafe extern "C" fn effect_specialnsmash_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.588, 0.922);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("handr"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.51, 0.588);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("handl"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.51, 0.588);
    }
}

unsafe extern "C" fn effect_specialnsmash_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.471, 0.667);
        LAST_EFFECT_SET_RATE(agent, 0.7);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("handr"), 0, 0, 0, 0, 0, 0, 0.4, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.51, 0.588);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("handl"), 0, 0, 0, 0, 0, 0, 0.4, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.51, 0.588);
    }
}

unsafe extern "C" fn effect_specialnspeed_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 0.7, true);
        LAST_EFFECT_SET_COLOR(agent, 0.212, 0.51, 1.0);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.392, 0.549, 1.0);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.392, 0.549, 1.0);
    }
}

unsafe extern "C" fn effect_specialnspeed_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_hitstop_spark"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 0.259, 0.576, 1.0);
        LAST_EFFECT_SET_RATE(agent, 0.7);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.392, 0.549, 1.0);
        EFFECT_FOLLOW(agent, Hash40::new("sys_equip_end"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.6, true);
        LAST_EFFECT_SET_COLOR(agent, 0.392, 0.549, 1.0);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnbuster", 2 => effect_specialnbuster_c2, 3 => effect_specialnbuster_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnbuster", 2 => effect_specialnbuster_c2, 3 => effect_specialnbuster_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnjump", 2 => effect_specialnjump_c2, 3 => effect_specialnjump_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnjump", 2 => effect_specialnjump_c2, 3 => effect_specialnjump_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshield", 2 => effect_specialnshield_c2, 3 => effect_specialnshield_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshield", 2 => effect_specialnshield_c2, 3 => effect_specialnshield_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnsmash", 2 => effect_specialnsmash_c2, 3 => effect_specialnsmash_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnsmash", 2 => effect_specialnsmash_c2, 3 => effect_specialnsmash_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnspeed", 2 => effect_specialnspeed_c2, 3 => effect_specialnspeed_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnspeed", 2 => effect_specialnspeed_c2, 3 => effect_specialnspeed_c3);
}
