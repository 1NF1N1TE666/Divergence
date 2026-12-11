// Falco's blaster shot article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("falco_blaster_bullet");
    acmd::install(agent);
    agent.install();
}
