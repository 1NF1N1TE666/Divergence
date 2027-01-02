// Star Bit: the custom side specials' articles. Luma makes the Star Bits, by Rosalina's costume slot.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_ROSETTA, "rosetta", *WEAPON_KIND_ROSETTA_STARPIECE, Special::Side, &[(2, "starpiece_c2"), (3, "starpiece_c3")]);

    acmd::install();
}
