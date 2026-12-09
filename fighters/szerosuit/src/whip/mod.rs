// Zero Suit Samus whip article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("szerosuit_whip");
    acmd::install(agent);
    agent.install();
}
