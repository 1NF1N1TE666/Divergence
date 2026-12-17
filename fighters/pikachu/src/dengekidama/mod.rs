// Pikachu's air Thunder Jolt article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("pikachu_dengekidama");
    acmd::install(agent);
    agent.install();
}
