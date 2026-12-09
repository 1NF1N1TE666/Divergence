// Villager's sapling article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("murabito_sprout");
    acmd::install(agent);
    agent.install();
}
