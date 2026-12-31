// Lucario's Aura Sphere: installs its scripts.
use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;
mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_LUCARIO, "lucario", *WEAPON_KIND_LUCARIO_AURABALL, Special::Neutral, &[(2, "auraball_snaring"), (3, "auraball_piercing")]);

    let agent = &mut config::agent("lucario_auraball_snaring");
    acmd::install_snaring(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_piercing");
    acmd::install_piercing(agent);
    agent.install();
}
