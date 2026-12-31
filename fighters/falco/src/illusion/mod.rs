// Falco's illusion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_FALCO, "falco", *WEAPON_KIND_FALCO_ILLUSION, Special::Side, &[(2, "illusion_phase"), (5, "illusion_c5")]);

    let agent = &mut config::agent("falco_illusion_phase");
    acmd::install_phase(agent);
    agent.install();

    let agent = &mut config::agent("falco_illusion_c5");
    acmd::install_c5(agent);
    agent.install();
}
