// Ness's PK Flash article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_NESS, "ness", *WEAPON_KIND_NESS_PK_FLASH, Special::Neutral, &[(2, "pkflash_rising"), (3, "pkflash_freeze")]);

    acmd::install();
}
