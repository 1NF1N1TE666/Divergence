// Mario's F.L.U.D.D. water article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("mario_pumpwater");
    acmd::install(agent);
    agent.install();
}
