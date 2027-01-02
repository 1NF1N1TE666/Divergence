// Kirby's hammer: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_KIRBY, "kirby", *WEAPON_KIND_KIRBY_HAMMER, Special::Side, &[(3, "hammer_c3")]);

    acmd::install();
}
