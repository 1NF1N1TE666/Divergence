// Vanish's explosion. Gale's and Abyss's are Dionysus clones of it with no hitbox (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their script
pub fn install() {
    article_clones::register(*FIGHTER_KIND_SHEIK, "sheik", *WEAPON_KIND_SHEIK_FUSIN, Special::Up, &[(2, "fusin_gale"), (3, "fusin_abyss")]);

    for name in ["sheik_fusin_gale", "sheik_fusin_abyss"] {
        let agent = &mut config::agent(name);
        acmd::install(agent);
        agent.install();
    }
}
