use super::*;

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("koopajr_kart_jet"), false, true);
    }
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("muffler"), 8.8, -0.4, 3.8, 0, 0, 0, 0.5, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("muffler"), 8.8, -0.4, -3.8, 0, 0, 0, 0.5, true);
        }
        wait(lua_state, 8.0);
    }
}

unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("muffler"), 8.8, -0.4, 3.8, 0, 0, 0, 0.5, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("muffler"), 8.8, -0.4, -3.8, 0, 0, 0, 0.5, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("koopajr_kart_c3");
    agent.acmd("effect_specials", effect_specials_c3, Priority::High);
    agent.acmd("effect_specialairs", effect_specials_c3, Priority::High);
    agent.acmd("effect_specialsstart", effect_specialsstart_c3, Priority::High);
    agent.acmd("effect_specialairsstart", effect_specialsstart_c3, Priority::High);
    agent.install();
}
