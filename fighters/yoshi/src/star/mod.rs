// Yoshi's Star Drop star article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_YOSHI, "yoshi", *WEAPON_KIND_YOSHI_STAR, Special::Down, &[(2, "star_c2"), (3, "star_c3"), (4, "star_c4"), (5, "star_c5")]);

    let agent = &mut config::agent("yoshi_star_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("yoshi_star_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("yoshi_star_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("yoshi_star_c5");
    acmd::install_c5(agent);
    agent.install();
}
