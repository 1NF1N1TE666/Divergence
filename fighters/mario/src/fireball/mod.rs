// Mario's fireball article. Fast Fireball and Fire Orb are Dionysus clones of it (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_MARIO, "mario", *WEAPON_KIND_MARIO_FIREBALL, Special::Neutral, &[(2, "fireball_fast"), (3, "fireball_orb")]);

    let agent = &mut config::agent("mario_fireball_fast");
    acmd::install_fast(agent);
    agent.install();

    let agent = &mut config::agent("mario_fireball_orb");
    acmd::install_orb(agent);
    agent.install();
}
