// Fox's illusion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_FOX, "fox", *WEAPON_KIND_FOX_ILLUSION, Special::Side, &[(3, "illusion_c3"), (4, "illusion_phase")]);

    acmd::install();
}
