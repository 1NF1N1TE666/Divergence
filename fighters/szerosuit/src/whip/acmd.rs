// Zero Suit Samus whip: Plasma Dash (side custom 2) hides the whip and drops its lightning.

use super::*;
use config::Special;

// Plasma Dash: whip stays hidden the whole move
unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, false);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => acmd_stub);
}
