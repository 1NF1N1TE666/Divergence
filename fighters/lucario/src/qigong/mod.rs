// Lucario's Force Palm's burst: installs its scripts.
use super::*;
use config::Special;
use fighters::common::function_hooks::clones;
mod acmd;

// installs this file's scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_LUCARIO, "lucario", *WEAPON_KIND_LUCARIO_QIGONG, Special::Side, &[(2, "qigong_advancing"), (3, "qigong_distant")]);

    acmd::install();
}
