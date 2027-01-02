// Diddy's rocketbarrels flying loose. Rocketbarrel Attack's and Rocketbarrel Kaboom's are Dionysus clones of them
// (clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_DIDDY, "diddy", *WEAPON_KIND_DIDDY_BARRELJET, Special::Up, &[(2, "barreljet_attack"), (3, "barreljet_kaboom")]);

    acmd::install();
}
