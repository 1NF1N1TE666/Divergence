// Luigi's fireball article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_LUIGI, "luigi", *WEAPON_KIND_LUIGI_FIREBALL, Special::Neutral, &[(2, "fireball_bouncing"), (3, "fireball_ice")]);

    let agent = &mut config::agent("luigi_fireball_bouncing");
    acmd::install_bouncing(agent);
    agent.install();

    let agent = &mut config::agent("luigi_fireball_ice");
    acmd::install_ice(agent);
    agent.install();
}
