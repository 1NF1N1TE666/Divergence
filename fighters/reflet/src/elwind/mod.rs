// Robin's Elwind article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_REFLET, "reflet", *WEAPON_KIND_REFLET_ELWIND, Special::Up, &[(2, "elwind_c2"), (3, "elwind_c3"), (4, "elwind_c4"), (5, "elwind_c5"), (6, "elwind_c6"), (7, "elwind_c7")]);

    let agent = &mut config::agent("reflet_elwind_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("reflet_elwind_c7");
    acmd::install_c7(agent);
    agent.install();
}
