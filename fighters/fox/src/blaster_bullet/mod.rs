// Fox's blaster shot article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_FOX, "fox", *WEAPON_KIND_FOX_BLASTER_BULLET, Special::Neutral, &[(2, "blaster_bullet_impact"), (3, "blaster_bullet_charge"), (4, "blaster_bullet_explosive"), (5, "blaster_bullet_burst")]);

    let agent = &mut config::agent("fox_blaster_bullet_impact");
    acmd::install_impact(agent);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_charge");
    acmd::install_charge(agent);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_explosive");
    acmd::install_explosive(agent);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_burst");
    acmd::install_burst(agent);
    agent.install();
}
