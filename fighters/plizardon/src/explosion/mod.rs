// Charizard's Flare Blitz explosion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PLIZARDON, "plizardon", *WEAPON_KIND_PLIZARDON_EXPLOSION, Special::Side, &[(2, "explosion_c2"), (3, "explosion_c3")]);

    let agent = &mut config::agent("plizardon_explosion_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("plizardon_explosion_c3");
    acmd::install_c3(agent);
    agent.install();
}
