// Ness's PK Fire article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_NESS, "ness", *WEAPON_KIND_NESS_PK_FIRE, Special::Side, &[(2, "pkfire_bonfire"), (3, "pkfire_burst")]);

    let agent = &mut config::agent("ness_pkfire_bonfire");
    acmd::install_bonfire(agent);
    agent.install();

    let agent = &mut config::agent("ness_pkfire_burst");
    acmd::install_burst(agent);
    agent.install();
}
