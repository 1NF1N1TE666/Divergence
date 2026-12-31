// Wario's customs bikes: Speeding Bike and Burying Bike, each its own clone.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// registers the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_WARIO, "wario", *WEAPON_KIND_WARIO_WARIOBIKE, Special::Side, &[(2, "wariobike_speeding"), (3, "wariobike_burying")]);

    let agent = &mut config::agent("wario_wariobike_speeding");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("wario_wariobike_burying");
    acmd::install_c3(agent);
    agent.install();
}
