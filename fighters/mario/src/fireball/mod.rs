// Mario's fireball article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("mario_fireball");
    acmd::install(agent);
    agent.install();
}
