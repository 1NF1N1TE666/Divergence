// Samus's bomb article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SAMUS, "samus", *WEAPON_KIND_SAMUS_BOMB, Special::Down, &[(2, "bomb_c2"), (3, "bomb_c3")]);

    let agent = &mut config::agent("samus_bomb_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("samus_bomb_c3");
    acmd::install_c3(agent);
    agent.install();
}
