// Fox's illusion article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_FOX, "fox", *WEAPON_KIND_FOX_ILLUSION, Special::Side, &[(3, "illusion_c3"), (4, "illusion_phase")]);

    let agent = &mut config::agent("fox_illusion_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("fox_illusion_phase");
    acmd::install_phase(agent);
    agent.install();
}
