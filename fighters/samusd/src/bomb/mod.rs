// Dark Samus's bomb article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_SAMUSD, "samusd", *WEAPON_KIND_SAMUSD_BOMB, Special::Down, &[(2, "bomb_c2"), (3, "bomb_c3")]);

    acmd::install();
}
