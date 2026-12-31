// The hydrant's water: custom 2 is a clone of it. installs their scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PACMAN, "pacman", *WEAPON_KIND_PACMAN_FIREHYDRANT_WATER, Special::Down, &[(2, "firehydrantwater_flames")]);

    let agent = &mut config::agent("pacman_firehydrantwater_flames");
    acmd::install_c2(agent);
    agent.install();
}
