// Charizard's flames article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_PLIZARDON, "plizardon", *WEAPON_KIND_PLIZARDON_BREATH, Special::Neutral, &[(2, "breath_c2"), (3, "breath_c3")]);

    acmd::install();
}
