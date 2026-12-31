// Mega Man's Leaf Shield article. Skull Barrier and Plant Barrier are Dionysus clones of it (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_ROCKMAN, "rockman", *WEAPON_KIND_ROCKMAN_LEAFSHIELD, Special::Down, &[(2, "skullbarrier"), (3, "plantbarrier")]);

    let agent = &mut config::agent("rockman_skullbarrier");
    acmd::install_skull(agent);
    agent.install();

    let agent = &mut config::agent("rockman_plantbarrier");
    acmd::install_plant(agent);
    agent.install();
}
