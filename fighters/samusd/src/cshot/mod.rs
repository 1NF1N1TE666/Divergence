// Dark Samus's Charge Shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SAMUSD, "samusd", *WEAPON_KIND_SAMUSD_CSHOT, Special::Neutral, &[(2, "cshot_c2"), (4, "cshot_c4"), (5, "cshot_c5"), (6, "cshot_c6"), (7, "cshot_c7")]);

    let agent = &mut config::agent("samusd_cshot_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("samusd_cshot_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("samusd_cshot_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("samusd_cshot_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("samusd_cshot_c7");
    acmd::install_c7(agent);
    agent.install();
}
