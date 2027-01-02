// Sheik's needles. Penetrating Needles' and Paralyzing Needle's are Dionysus clones of them (clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SHEIK, "sheik", *WEAPON_KIND_SHEIK_NEEDLE, Special::Neutral, &[(2, "needle_penetrating"), (3, "needle_paralyzing")]);

    acmd::install();
}
