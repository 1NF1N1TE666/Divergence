use super::*;

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
}

unsafe extern "C" fn effect_specialsmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("kirby_onigoroshi_smoke"), Hash40::new("have"), 0, 15, 0, 0, 0, 0, 1.4, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("kirby_hammer_c3");
    agent.acmd("effect_specials", effect_specials_c3, Priority::High);
    agent.acmd("effect_specialairs", effect_specials_c3, Priority::High);
    agent.acmd("effect_specialsmax", effect_specialsmax_c3, Priority::High);
    agent.acmd("effect_specialairsmax", effect_specialsmax_c3, Priority::High);
    agent.install();
}
