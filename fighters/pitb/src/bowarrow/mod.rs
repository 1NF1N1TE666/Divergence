// Dark Pit's arrow article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_PITB, "pitb", *WEAPON_KIND_PITB_BOWARROW, Special::Neutral, &[(2, "bowarrow_c2"), (3, "bowarrow_c3")]);

    acmd::install();
}
