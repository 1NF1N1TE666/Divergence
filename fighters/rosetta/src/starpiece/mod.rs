// Star Bit: the custom side specials. Luma makes the Star Bits, so the custom is read from Rosalina.

use super::*;
use config::Special;

mod acmd;

// Rosalina's side special
unsafe fn side_custom(boma: *mut BattleObjectModuleAccessor) -> u8 {
    config::custom_number(params::rosalina(boma), Special::Side)
}

// installs this file's hooks
pub fn install() {
    let agent = &mut config::agent("rosetta_starpiece");
    acmd::install(agent);
    agent.install();
}
