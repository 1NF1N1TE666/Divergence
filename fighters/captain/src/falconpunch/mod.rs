// Captain Falcon's Falcon Punch bird article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_CAPTAIN, "captain", *WEAPON_KIND_CAPTAIN_FALCONPUNCH, Special::Neutral, &[(3, "falconpunch_mighty")]);

    acmd::install();
}
