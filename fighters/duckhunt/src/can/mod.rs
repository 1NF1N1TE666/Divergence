// Duck Hunt's can: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_DUCKHUNT, "duckhunt", *WEAPON_KIND_DUCKHUNT_CAN, Special::Neutral, &[(2, "can_c2"), (3, "can_c3")]);

    acmd::install();
}
