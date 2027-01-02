// Counter Surge's dragon, which carries the blow: installs its crosses' scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_KAMUI, "kamui", *WEAPON_KIND_KAMUI_WATERDRAGON, Special::Down, &[(3, "waterdragon_c3"), (4, "waterdragon_c4"), (5, "waterdragon_c5"), (6, "waterdragon_c6"), (7, "waterdragon_c7"), (8, "waterdragon_c8"), (9, "waterdragon_c9")]);

    acmd::install();
}
