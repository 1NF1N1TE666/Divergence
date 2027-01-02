// King Dedede's Gordo: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_DEDEDE, "dedede", *WEAPON_KIND_DEDEDE_GORDO, Special::Side, &[(2, "gordo_c2"), (3, "gordo_c3")]);

    acmd::install();
}
