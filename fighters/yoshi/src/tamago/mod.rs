// Yoshi's egg article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_YOSHI, "yoshi", *WEAPON_KIND_YOSHI_TAMAGO, Special::Up, &[(3, "tamago_c3")]);

    acmd::install();
}
