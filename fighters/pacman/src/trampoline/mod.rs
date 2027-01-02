// Pac-Man's trampoline: custom 3 is a clone of it. installs their scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_PACMAN, "pacman", *WEAPON_KIND_PACMAN_TRAMPOLINE, Special::Up, &[(3, "trampoline_meteor")]);

    acmd::install();
}
