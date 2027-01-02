// Lucario's Aura Sphere: installs its scripts.
use super::*;
use config::Special;
use fighters::common::function_hooks::clones;
mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_LUCARIO, "lucario", *WEAPON_KIND_LUCARIO_AURABALL, Special::Neutral, &[(2, "auraball_snaring"), (3, "auraball_piercing"), (4, "auraball_c4"), (5, "auraball_c5"), (6, "auraball_c6"), (7, "auraball_c7")]);

    acmd::install();
}
