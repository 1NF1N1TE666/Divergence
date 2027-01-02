// Mario's fireball article. Fast Fireball and Fire Orb are Dionysus clones of it (clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MARIO, "mario", *WEAPON_KIND_MARIO_FIREBALL, Special::Neutral, &[(2, "fireball_fast"), (3, "fireball_orb")]);

    acmd::install();
}
