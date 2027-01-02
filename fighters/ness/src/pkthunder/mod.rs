// Ness's PK Thunder article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_NESS, "ness", *WEAPON_KIND_NESS_PK_THUNDER, Special::Up, &[(2, "pkthunder_lasting"), (3, "pkthunder_rolling")]);

    acmd::install();
}
