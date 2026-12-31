// Greninja's water article: installs its custom scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_GEKKOUGA, "gekkouga", *WEAPON_KIND_GEKKOUGA_WATER, Special::Up, &[(2, "water_c2"), (3, "water_c3")]);

    let agent = &mut config::agent("gekkouga_water_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("gekkouga_water_c3");
    acmd::install_c3(agent);
    agent.install();
}
