// Wii Fit Trainer's hula hoops: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_WIIFIT, "wiifit", *WEAPON_KIND_WIIFIT_HULAHOOP, Special::Up, &[(2, "hulahoop_c2"), (3, "hulahoop_c3")]);

    acmd::install();
}
