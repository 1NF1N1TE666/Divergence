// Pit's arrow article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PIT, "pit", *WEAPON_KIND_PIT_BOWARROW, Special::Neutral, &[(2, "bowarrow_c2"), (3, "bowarrow_c3")]);

    let agent = &mut config::agent("pit_bowarrow_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("pit_bowarrow_c3");
    acmd::install_c3(agent);
    agent.install();
}
