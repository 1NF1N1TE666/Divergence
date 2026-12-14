// Zero Suit Samus whip: Plasma Dash (side custom 2) hides the whip; Electromagnetic Net (neutral custom 3) turns the gun's lightning blue.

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

// Electromagnetic Net: vanilla gun flash, blue lightning along the plasma whip bones
unsafe extern "C" fn effect_shoot_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_whip_flash"), Hash40::new("plasmawhip1"), 1, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FLW_POS(agent, Hash40::new("szero_whip"), Hash40::new("attach"), 0, 0, 0, 0, 0, 0, 0.7, true);
        for bone in ["plasmawhip3", "plasmawhip4", "plasmawhip5", "plasmawhip6", "plasmawhip7", "plasmawhip8"] {
            EFFECT_FOLLOW(agent, Hash40::new("szerosuit_net_lightning"), Hash40::new(bone), 0, 0, 0, 0, 0, 0, 0.6, true);
        }
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specials_c2);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_shoot", 3 => effect_shoot_c3);
}
