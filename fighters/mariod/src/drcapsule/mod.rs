// Dr. Mario's capsule article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("mariod_drcapsule");
    acmd::install(agent);
    agent.install();
}
