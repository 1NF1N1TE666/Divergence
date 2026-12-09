// Mario's F.L.U.D.D. article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("mario_pump");
    acmd::install(agent);
    agent.install();
}
