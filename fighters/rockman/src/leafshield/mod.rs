// Mega Man's Leaf Shield article. Skull Barrier and Plant Barrier are Dionysus clones of it (clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_ROCKMAN, "rockman", *WEAPON_KIND_ROCKMAN_LEAFSHIELD, Special::Down, &[(2, "skullbarrier"), (3, "plantbarrier")]);

    acmd::install();
}
