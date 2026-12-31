// Yoshi's egg article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_YOSHI, "yoshi", *WEAPON_KIND_YOSHI_TAMAGO, Special::Up, &[(3, "tamago_c3")]);

    let agent = &mut config::agent("yoshi_tamago_c3");
    acmd::install_c3(agent);
    agent.install();
}
