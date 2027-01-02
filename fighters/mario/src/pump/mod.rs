// Mario's F.L.U.D.D. article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MARIO, "mario", *WEAPON_KIND_MARIO_PUMP, Special::Down, &[(2, "pump_scalding"), (3, "pump_pressure")]);

    acmd::install();
}
