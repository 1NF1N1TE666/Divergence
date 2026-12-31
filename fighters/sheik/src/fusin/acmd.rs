use super::*;

unsafe extern "C" fn game_explosion_none(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    wait(lua_state, 4.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
}

pub fn install(agent: &mut Agent) {
    agent.acmd("game_explosion", game_explosion_none, Priority::High);
}
