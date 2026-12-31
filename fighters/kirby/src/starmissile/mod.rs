// Kirby's star: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KIRBY, "kirby", *WEAPON_KIND_KIRBY_STARMISSILE, Special::Neutral, &[(3, "starmissile_c3")]);

    let agent = &mut config::agent("kirby_starmissile_c3");
    acmd::install_c3(agent);
    agent.install();
}
