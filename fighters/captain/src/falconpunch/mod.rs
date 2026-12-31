// Captain Falcon's Falcon Punch bird article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_CAPTAIN, "captain", *WEAPON_KIND_CAPTAIN_FALCONPUNCH, Special::Neutral, &[(3, "falconpunch_thrust")]);

    let agent = &mut config::agent("captain_falconpunch_thrust");
    acmd::install_thrust(agent);
    agent.install();
}
