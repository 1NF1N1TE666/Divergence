// Villager's Lloid Rocket article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("murabito_clayrocket");
    acmd::install(agent);
    agent.install();
}
