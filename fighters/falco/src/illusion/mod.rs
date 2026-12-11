// Falco's illusion article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("falco_illusion");
    acmd::install(agent);
    agent.install();
}
