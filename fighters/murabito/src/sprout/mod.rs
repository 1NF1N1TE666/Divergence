// Villager's sapling article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_MURABITO, "murabito", *WEAPON_KIND_MURABITO_SPROUT, Special::Down, &[(2, "sprout_c2")]);

    let agent = &mut config::agent("murabito_sprout_c2");
    acmd::install_c2(agent);
    agent.install();
}
