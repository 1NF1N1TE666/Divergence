// Ness's PK Thunder article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_NESS, "ness", *WEAPON_KIND_NESS_PK_THUNDER, Special::Up, &[(2, "pkthunder_lasting"), (3, "pkthunder_rolling")]);

    let agent = &mut config::agent("ness_pkthunder_lasting");
    acmd::install_lasting(agent);
    agent.install();

    let agent = &mut config::agent("ness_pkthunder_rolling");
    acmd::install_rolling(agent);
    agent.install();
}
