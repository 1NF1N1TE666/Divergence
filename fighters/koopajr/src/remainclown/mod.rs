// Bowser Jr.'s abandoned Clown Car: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KOOPAJR, "koopajr", *WEAPON_KIND_KOOPAJR_REMAINCLOWN, Special::Up, &[(2, "remainclown_c2"), (3, "remainclown_c3")]);

    let agent = &mut config::agent("koopajr_remainclown_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("koopajr_remainclown_c3");
    acmd::install_c3(agent);
    agent.install();
}
