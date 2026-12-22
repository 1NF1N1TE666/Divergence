// Lucario's Force Palm's burst: installs its scripts.
use super::*;
mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("lucario_qigong");
    acmd::install(agent);
    agent.install();
}
