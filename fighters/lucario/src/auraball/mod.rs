// Lucario's Aura Sphere: installs its scripts.
use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;
mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_LUCARIO, "lucario", *WEAPON_KIND_LUCARIO_AURABALL, Special::Neutral, &[(2, "auraball_snaring"), (3, "auraball_piercing"), (4, "auraball_c4"), (5, "auraball_c5"), (6, "auraball_c6"), (7, "auraball_c7")]);

    let agent = &mut config::agent("lucario_auraball_snaring");
    acmd::install_snaring(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_piercing");
    acmd::install_piercing(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("lucario_auraball_c7");
    acmd::install_c7(agent);
    agent.install();
}
