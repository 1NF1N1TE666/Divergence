// Ike's thrown sword: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_IKE, "ike", *WEAPON_KIND_IKE_SWORD, Special::Up, &[(2, "sword_drive"), (3, "sword_wave")]);

    acmd::install();
}
