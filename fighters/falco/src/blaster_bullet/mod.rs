// Falco's blaster shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_FALCO, "falco", *WEAPON_KIND_FALCO_BLASTER_BULLET, Special::Neutral, &[(2, "blaster_bullet_explosive"), (3, "blaster_bullet_burst"), (4, "blaster_bullet_impact"), (5, "blaster_bullet_charge")]);

    acmd::install();
}
