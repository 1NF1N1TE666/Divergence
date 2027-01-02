// Robin's Arcfire article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_REFLET, "reflet", *WEAPON_KIND_REFLET_GIGAFIRE, Special::Side, &[(2, "gigafire_c2"), (3, "gigafire_c3")]);

    acmd::install();
}
