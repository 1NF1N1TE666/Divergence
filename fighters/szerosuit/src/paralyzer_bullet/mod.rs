// Zero Suit Samus paralyzer bullet article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SZEROSUIT, "szerosuit", *WEAPON_KIND_SZEROSUIT_PARALYZER_BULLET, Special::Neutral, &[(2, "paralyzer_bullet_c2"), (3, "paralyzer_bullet_c3")]);

    acmd::install();
}
