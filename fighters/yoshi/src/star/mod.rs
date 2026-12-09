// Yoshi's Star Drop star article: installs its scripts.

use super::*;
use config::Special;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("yoshi_star");
    acmd::install(agent);
    agent.install();
}
