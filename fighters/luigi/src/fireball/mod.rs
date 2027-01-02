// Luigi's fireball article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_LUIGI, "luigi", *WEAPON_KIND_LUIGI_FIREBALL, Special::Neutral, &[(2, "fireball_bouncing"), (3, "fireball_ice")]);

    acmd::install();
}
