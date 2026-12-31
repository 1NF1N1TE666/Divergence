// Mario's F.L.U.D.D. article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_MARIO, "mario", *WEAPON_KIND_MARIO_PUMP, Special::Down, &[(2, "pump_scalding"), (3, "pump_pressure")]);

    let agent = &mut config::agent("mario_pump_scalding");
    acmd::install_scalding(agent);
    agent.install();

    let agent = &mut config::agent("mario_pump_pressure");
    acmd::install_pressure(agent);
    agent.install();
}
