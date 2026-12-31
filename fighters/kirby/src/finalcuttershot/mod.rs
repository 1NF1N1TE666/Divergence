// Kirby's Final Cutter wave: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KIRBY, "kirby", *WEAPON_KIND_KIRBY_FINALCUTTERSHOT, Special::Up, &[(2, "finalcuttershot_c2")]);

    let agent = &mut config::agent("kirby_finalcuttershot_c2");
    acmd::install_c2(agent);
    agent.install();
}
