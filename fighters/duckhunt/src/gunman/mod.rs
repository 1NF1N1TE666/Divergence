// Duck Hunt's gunmen: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_DUCKHUNT, "duckhunt", *WEAPON_KIND_DUCKHUNT_GUNMAN, Special::Down, &[(2, "gunman_c2"), (3, "gunman_c3")]);

    let agent = &mut config::agent("duckhunt_gunman_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("duckhunt_gunman_c3");
    acmd::install_c3(agent);
    agent.install();
}
