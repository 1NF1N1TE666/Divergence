// Captain Falcon's Falcon Punch bird article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("captain_falconpunch");
    acmd::install(agent);
    agent.install();
}
