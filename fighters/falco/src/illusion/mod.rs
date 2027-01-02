// Falco's illusion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_FALCO, "falco", *WEAPON_KIND_FALCO_ILLUSION, Special::Side, &[(2, "illusion_phase"), (5, "illusion_c5")]);

    acmd::install();
}
