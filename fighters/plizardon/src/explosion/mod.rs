// Charizard's Flare Blitz explosion article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("plizardon_explosion");
    acmd::install(agent);
    agent.install();
}
