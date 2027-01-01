// Young Link's boomerang: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_YOUNGLINK, "younglink", *WEAPON_KIND_YOUNGLINK_BOOMERANG, Special::Side, &[(2, "boomerang_c2"), (3, "boomerang_c3"), (4, "boomerang_c4"), (5, "boomerang_c5")]);

    let agent = &mut config::agent("younglink_boomerang_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("younglink_boomerang_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("younglink_boomerang_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("younglink_boomerang_c5");
    acmd::install_c5(agent);
    agent.install();
}
