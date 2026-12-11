// Robin's Arcfire article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("reflet_gigafire");
    acmd::install(agent);
    agent.install();
}
