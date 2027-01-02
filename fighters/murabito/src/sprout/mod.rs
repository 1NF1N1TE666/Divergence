// Villager's sapling article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MURABITO, "murabito", *WEAPON_KIND_MURABITO_SPROUT, Special::Down, &[(2, "sprout_c2")]);

    acmd::install();
}
