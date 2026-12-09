// Mr. Game & Watch's Chef food article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("gamewatch_food");
    acmd::install(agent);
    agent.install();
}
