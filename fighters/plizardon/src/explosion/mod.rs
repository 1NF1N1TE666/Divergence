// Charizard's Flare Blitz explosion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_PLIZARDON, "plizardon", *WEAPON_KIND_PLIZARDON_EXPLOSION, Special::Side, &[(2, "explosion_c2"), (3, "explosion_c3")]);

    acmd::install();
}
