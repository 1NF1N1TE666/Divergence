// Wario's customs bikes: Speeding Bike and Burying Bike, each its own clone.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// registers the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_WARIO, "wario", *WEAPON_KIND_WARIO_WARIOBIKE, Special::Side, &[(2, "wariobike_speeding"), (3, "wariobike_burying")]);

    acmd::install();
}
