// Dr. Mario's capsule article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_MARIOD, "mariod", *WEAPON_KIND_MARIOD_DRCAPSULE, Special::Neutral, &[(2, "drcapsule_fast"), (3, "drcapsule_mega")]);

    acmd::install();
}
