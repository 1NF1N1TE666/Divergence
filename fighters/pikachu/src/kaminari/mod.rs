// Pikachu's Thunder bolt article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_PIKACHU, "pikachu", *WEAPON_KIND_PIKACHU_KAMINARI, Special::Down, &[(3, "kaminari_c3")]);

    acmd::install();
}
