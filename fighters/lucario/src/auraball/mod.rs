// Lucario's Aura Sphere: installs its scripts.
use super::*;
mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("lucario_auraball");
    acmd::install(agent);
    agent.install();
}
