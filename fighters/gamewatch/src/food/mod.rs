// Mr. Game & Watch's Chef food article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_GAMEWATCH, "gamewatch", *WEAPON_KIND_GAMEWATCH_FOOD, Special::Neutral, &[(2, "food_c2"), (3, "food_c3")]);

    let agent = &mut config::agent("gamewatch_food_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("gamewatch_food_c3");
    acmd::install_c3(agent);
    agent.install();
}
