// Villager's watering can water article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MURABITO, "murabito", *WEAPON_KIND_MURABITO_SPRINKLING_WATER, Special::Down, &[(2, "sprinkling_water_c2"), (3, "sprinkling_water_c3")]);

    acmd::install();
}
