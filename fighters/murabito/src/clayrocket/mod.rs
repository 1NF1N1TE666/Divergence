// Villager's Lloid Rocket article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MURABITO, "murabito", *WEAPON_KIND_MURABITO_CLAYROCKET, Special::Side, &[(2, "clayrocket_c2"), (3, "clayrocket_c3")]);

    acmd::install();
}
