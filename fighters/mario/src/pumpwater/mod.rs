// Mario's F.L.U.D.D. water article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MARIO, "mario", *WEAPON_KIND_MARIO_PUMP_WATER, Special::Down, &[(2, "pumpwater_scalding"), (3, "pumpwater_pressure")]);

    acmd::install();
}
