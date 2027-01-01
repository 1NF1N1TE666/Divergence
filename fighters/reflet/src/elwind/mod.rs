// Robin's Elwind article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_REFLET, "reflet", *WEAPON_KIND_REFLET_ELWIND, Special::Up, &[(2, "elwind_c2"), (3, "elwind_c3")]);

    let agent = &mut config::agent("reflet_elwind_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c3");
    acmd::install_c3(agent);
    agent.install();
}
