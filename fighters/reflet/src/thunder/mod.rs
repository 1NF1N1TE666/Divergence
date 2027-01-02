// Robin's thunder article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_REFLET, "reflet", *WEAPON_KIND_REFLET_THUNDER, Special::Neutral, &[(2, "thunder_c2"), (3, "thunder_c3")]);

    acmd::install();
}
