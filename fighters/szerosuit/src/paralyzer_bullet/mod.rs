// Zero Suit Samus paralyzer bullet article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("szerosuit_paralyzer_bullet");
    acmd::install(agent);
    agent.install();
}
