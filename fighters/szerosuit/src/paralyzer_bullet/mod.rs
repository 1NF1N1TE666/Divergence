// Zero Suit Samus paralyzer bullet article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SZEROSUIT, "szerosuit", *WEAPON_KIND_SZEROSUIT_PARALYZER_BULLET, Special::Neutral, &[(2, "paralyzer_bullet_c2"), (3, "paralyzer_bullet_c3"), (4, "paralyzer_bullet_c4"), (5, "paralyzer_bullet_c5")]);

    let agent = &mut config::agent("szerosuit_paralyzer_bullet_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("szerosuit_paralyzer_bullet_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("szerosuit_paralyzer_bullet_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("szerosuit_paralyzer_bullet_c5");
    acmd::install_c5(agent);
    agent.install();
}
