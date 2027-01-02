// Toon Link's boomerang: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_TOONLINK, "toonlink", *WEAPON_KIND_TOONLINK_BOOMERANG, Special::Side, &[(2, "boomerang_c2"), (3, "boomerang_c3"), (4, "boomerang_c4"), (5, "boomerang_c5")]);

    acmd::install();
}
