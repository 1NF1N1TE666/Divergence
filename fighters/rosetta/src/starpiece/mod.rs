// Star Bit: the custom side specials' articles. Luma makes the Star Bits, by Rosalina's costume slot.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_ROSETTA, "rosetta", *WEAPON_KIND_ROSETTA_STARPIECE, Special::Side, &[(2, "starpiece_c2"), (3, "starpiece_c3")]);

    let agent = &mut config::agent("rosetta_starpiece_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("rosetta_starpiece_c3");
    acmd::install_c3(agent);
    agent.install();
}
