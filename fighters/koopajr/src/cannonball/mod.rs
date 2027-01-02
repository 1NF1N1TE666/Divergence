// Bowser Jr.'s cannonball: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_KOOPAJR, "koopajr", *WEAPON_KIND_KOOPAJR_CANNONBALL, Special::Neutral, &[(2, "cannonball_c2"), (3, "cannonball_c3")]);

    acmd::install();
}
