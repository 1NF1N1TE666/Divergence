// Samus's Charge Shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SAMUS, "samus", *WEAPON_KIND_SAMUS_CSHOT, Special::Neutral, &[(2, "cshot_c2")]);

    let agent = &mut config::agent("samus_cshot_c2");
    acmd::install_c2(agent);
    agent.install();
}
