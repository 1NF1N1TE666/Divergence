// Ike's thrown sword: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("ike_sword");
    acmd::install(agent);
    agent.install();
}
