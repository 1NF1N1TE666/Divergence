use super::*;
use config::Special;

unsafe extern "C" fn game_move_phase(agent: &mut L2CAgentBase) {
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_moveair", 2 => game_move_phase);
    config::custom_acmd!(agent, Special::Side, "game_moveground", 2 => game_move_phase);
}
