// Bowser Jr.'s abandoned Clown Car: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_KOOPAJR, "koopajr", *WEAPON_KIND_KOOPAJR_REMAINCLOWN, Special::Up, &[(2, "remainclown_c2"), (3, "remainclown_c3")]);

    acmd::install();
}
