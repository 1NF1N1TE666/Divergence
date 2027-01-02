// Dark Samus's Super Missile article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SAMUSD, "samusd", *WEAPON_KIND_SAMUSD_SUPERMISSILE, Special::Side, &[(2, "supermissile_c2"), (3, "supermissile_c3")]);

    acmd::install();
}
