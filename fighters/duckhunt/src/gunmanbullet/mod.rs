// Duck Hunt's gunmen's shot: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_DUCKHUNT, "duckhunt", *WEAPON_KIND_DUCKHUNT_GUNMANBULLET, Special::Down, &[(2, "gunmanbullet_c2"), (3, "gunmanbullet_c3")]);

    acmd::install();
}
