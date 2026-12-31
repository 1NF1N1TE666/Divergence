// Robin's Arcfire article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_REFLET, "reflet", *WEAPON_KIND_REFLET_GIGAFIRE, Special::Side, &[(2, "gigafire_c2"), (3, "gigafire_c3")]);

    let agent = &mut config::agent("reflet_gigafire_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("reflet_gigafire_c3");
    acmd::install_c3(agent);
    agent.install();
}
