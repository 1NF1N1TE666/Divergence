// Diddy's rocketbarrels flying loose. Rocketbarrel Attack's and Rocketbarrel Kaboom's are Dionysus clones of them
// (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_DIDDY, "diddy", *WEAPON_KIND_DIDDY_BARRELJET, Special::Up, &[(2, "barreljet_attack"), (3, "barreljet_kaboom")]);

    let agent = &mut config::agent("diddy_barreljet_attack");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("diddy_barreljet_kaboom");
    acmd::install_c3(agent);
    agent.install();
}
