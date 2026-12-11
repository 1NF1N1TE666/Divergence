// Falco's illusion: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// Falco Phase: afterimage with no hitbox.
unsafe extern "C" fn game_move_phase(agent: &mut L2CAgentBase) {

}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_moveair", 2 => game_move_phase);
    config::custom_acmd!(agent, Special::Side, "game_moveground", 2 => game_move_phase);
}
