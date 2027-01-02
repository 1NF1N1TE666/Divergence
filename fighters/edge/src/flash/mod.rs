// Scintilla's flash, which carries the blow: installs its crosses' scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_EDGE, "edge", *WEAPON_KIND_EDGE_FLASH, Special::Down, &[(3, "flash_c3"), (4, "flash_c4"), (5, "flash_c5"), (6, "flash_c6"), (7, "flash_c7"), (8, "flash_c8"), (9, "flash_c9")]);

    acmd::install();
}
