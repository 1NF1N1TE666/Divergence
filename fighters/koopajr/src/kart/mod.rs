// Bowser Jr.'s Clown Kart: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KOOPAJR, "koopajr", *WEAPON_KIND_KOOPAJR_KART, Special::Side, &[(3, "kart_c3")]);

    let agent = &mut config::agent("koopajr_kart_c3");
    acmd::install_c3(agent);
    agent.install();
}
