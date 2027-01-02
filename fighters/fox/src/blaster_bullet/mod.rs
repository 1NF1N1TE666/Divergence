// Fox's blaster shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_FOX, "fox", *WEAPON_KIND_FOX_BLASTER_BULLET, Special::Neutral, &[(2, "blaster_bullet_impact"), (3, "blaster_bullet_charge"), (4, "blaster_bullet_explosive"), (5, "blaster_bullet_burst")]);

    acmd::install();
}
