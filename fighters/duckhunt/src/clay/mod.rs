// Duck Hunt's clay pigeon: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_DUCKHUNT, "duckhunt", *WEAPON_KIND_DUCKHUNT_CLAY, Special::Side, &[(2, "clay_c2"), (3, "clay_c3")]);

    acmd::install();
}
