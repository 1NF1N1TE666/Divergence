// Toon Link's boomerang: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_TOONLINK, "toonlink", *WEAPON_KIND_TOONLINK_BOOMERANG, Special::Side, &[(2, "boomerang_c2"), (3, "boomerang_c3")]);

    let agent = &mut config::agent("toonlink_boomerang_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("toonlink_boomerang_c3");
    acmd::install_c3(agent);
    agent.install();
}
