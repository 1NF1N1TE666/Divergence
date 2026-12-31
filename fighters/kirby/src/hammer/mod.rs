// Kirby's hammer: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KIRBY, "kirby", *WEAPON_KIND_KIRBY_HAMMER, Special::Side, &[(3, "hammer_c3")]);

    let agent = &mut config::agent("kirby_hammer_c3");
    acmd::install_c3(agent);
    agent.install();
}
