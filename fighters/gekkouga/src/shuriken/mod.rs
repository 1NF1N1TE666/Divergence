// Greninja's shuriken article: installs its custom scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_GEKKOUGA, "gekkouga", *WEAPON_KIND_GEKKOUGA_SHURIKEN, Special::Neutral, &[(2, "shuriken_c2"), (3, "shuriken_c3"), (4, "shuriken_c4"), (5, "shuriken_c5")]);

    let agent = &mut config::agent("gekkouga_shuriken_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("gekkouga_shuriken_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("gekkouga_shuriken_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("gekkouga_shuriken_c5");
    acmd::install_c5(agent);
    agent.install();
}
