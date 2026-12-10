// Dark Pit's arrow article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("pitb_bowarrow");
    acmd::install(agent);
    agent.install();
}
