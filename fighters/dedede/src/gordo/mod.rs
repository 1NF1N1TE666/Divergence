// King Dedede's Gordo: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_DEDEDE, "dedede", *WEAPON_KIND_DEDEDE_GORDO, Special::Side, &[(2, "gordo_c2"), (3, "gordo_c3")]);

    let agent = &mut config::agent("dedede_gordo_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("dedede_gordo_c3");
    acmd::install_c3(agent);
    agent.install();
}
