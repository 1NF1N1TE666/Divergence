// Sheik's needles. Penetrating Needles' and Paralyzing Needle's are Dionysus clones of them (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SHEIK, "sheik", *WEAPON_KIND_SHEIK_NEEDLE, Special::Neutral, &[(2, "needle_penetrating"), (3, "needle_paralyzing")]);

    let agent = &mut config::agent("sheik_needle_penetrating");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("sheik_needle_paralyzing");
    acmd::install_c3(agent);
    agent.install();
}
