// Charizard's flames article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PLIZARDON, "plizardon", *WEAPON_KIND_PLIZARDON_BREATH, Special::Neutral, &[(2, "breath_c2"), (3, "breath_c3")]);

    let agent = &mut config::agent("plizardon_breath_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("plizardon_breath_c3");
    acmd::install_c3(agent);
    agent.install();
}
