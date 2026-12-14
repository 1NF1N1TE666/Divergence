// Greninja's shuriken article: installs its custom scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("gekkouga_shuriken");
    acmd::install(agent);
    agent.install();
}
