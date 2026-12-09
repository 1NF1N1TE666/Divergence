// Villager's tree article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("murabito_tree");
    acmd::install(agent);
    agent.install();
}
