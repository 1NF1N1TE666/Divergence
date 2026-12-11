// Robin's thunder article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("reflet_thunder");
    acmd::install(agent);
    agent.install();
}
