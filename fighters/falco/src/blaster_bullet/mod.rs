// Falco's blaster shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_FALCO, "falco", *WEAPON_KIND_FALCO_BLASTER_BULLET, Special::Neutral, &[(2, "blaster_bullet_explosive"), (3, "blaster_bullet_burst"), (4, "blaster_bullet_impact"), (5, "blaster_bullet_charge")]);

    let agent = &mut config::agent("falco_blaster_bullet_explosive");
    acmd::install_explosive(agent);
    agent.install();

    let agent = &mut config::agent("falco_blaster_bullet_burst");
    acmd::install_burst(agent);
    agent.install();

    let agent = &mut config::agent("falco_blaster_bullet_impact");
    acmd::install_impact(agent);
    agent.install();

    let agent = &mut config::agent("falco_blaster_bullet_charge");
    acmd::install_charge(agent);
    agent.install();
}
