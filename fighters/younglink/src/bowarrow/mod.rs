// Young Link's arrows: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_YOUNGLINK, "younglink", *WEAPON_KIND_YOUNGLINK_BOWARROW, Special::Neutral, &[(2, "bowarrow_c2"), (3, "bowarrow_c3"), (4, "bowarrow_c4"), (5, "bowarrow_c5")]);

    let agent = &mut config::agent("younglink_bowarrow_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("younglink_bowarrow_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("younglink_bowarrow_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("younglink_bowarrow_c5");
    acmd::install_c5(agent);
    agent.install();
}
