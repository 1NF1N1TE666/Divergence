// Charizard's flames article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("plizardon_breath");
    acmd::install(agent);
    agent.install();
}
