// Pac-Man's hydrant: customs 2 and 3 are clones of it. installs their scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// claude code: On-Fire Hydrant: the game splashes water at the holes on every shot, so it goes before it is drawn
unsafe extern "C" fn onfire_no_splash(weapon: &mut L2CWeaponCommon) {
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("pacman_fireplug_mzl"), true, true);
}

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PACMAN, "pacman", *WEAPON_KIND_PACMAN_FIREHYDRANT, Special::Down, &[(2, "firehydrant_onfire"), (3, "firehydrant_dire")]);

    let agent = &mut config::agent("pacman_firehydrant_onfire");
    acmd::install_c2(agent);
    agent.on_line(Main, onfire_no_splash);
    agent.install();

    let agent = &mut config::agent("pacman_firehydrant_dire");
    acmd::install_c3(agent);
    agent.install();
}
