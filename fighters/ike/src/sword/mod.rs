// Ike's thrown sword: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_IKE, "ike", *WEAPON_KIND_IKE_SWORD, Special::Up, &[(2, "sword_drive"), (3, "sword_wave")]);

    let agent = &mut config::agent("ike_sword_drive");
    acmd::install_drive(agent);
    agent.install();

    let agent = &mut config::agent("ike_sword_wave");
    acmd::install_wave(agent);
    agent.install();
}
