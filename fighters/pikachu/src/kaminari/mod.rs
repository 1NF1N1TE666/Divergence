// Pikachu's Thunder bolt article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("pikachu_kaminari");
    acmd::install(agent);
    agent.install();
}
