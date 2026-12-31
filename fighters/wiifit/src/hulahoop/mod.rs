// Wii Fit Trainer's hula hoops: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_WIIFIT, "wiifit", *WEAPON_KIND_WIIFIT_HULAHOOP, Special::Up, &[(2, "hulahoop_c2"), (3, "hulahoop_c3")]);

    let agent = &mut config::agent("wiifit_hulahoop_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("wiifit_hulahoop_c3");
    acmd::install_c3(agent);
    agent.install();
}
