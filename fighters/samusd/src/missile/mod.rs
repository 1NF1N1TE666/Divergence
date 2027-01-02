// Dark Samus's homing missile article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SAMUSD, "samusd", *WEAPON_KIND_SAMUSD_MISSILE, Special::Side, &[(2, "missile_c2"), (3, "missile_c3")]);

    acmd::install();
}
