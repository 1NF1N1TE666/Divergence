// Villager's watering can water article: installs its scripts.

use super::*;

mod acmd;

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("murabito_sprinkling_water");
    acmd::install(agent);
    agent.install();
}
