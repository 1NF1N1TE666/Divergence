// Dark Samus's Charge Shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SAMUSD, "samusd", *WEAPON_KIND_SAMUSD_CSHOT, Special::Neutral, &[(2, "cshot_c2"), (4, "cshot_c4"), (5, "cshot_c5"), (6, "cshot_c6"), (7, "cshot_c7")]);

    acmd::install();
}
