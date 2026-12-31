// Samus's homing missile article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SAMUS, "samus", *WEAPON_KIND_SAMUS_MISSILE, Special::Side, &[(2, "missile_c2"), (3, "missile_c3")]);

    let agent = &mut config::agent("samus_missile_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("samus_missile_c3");
    acmd::install_c3(agent);
    agent.install();
}
