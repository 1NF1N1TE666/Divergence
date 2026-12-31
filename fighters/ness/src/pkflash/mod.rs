// Ness's PK Flash article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_NESS, "ness", *WEAPON_KIND_NESS_PK_FLASH, Special::Neutral, &[(2, "pkflash_rising"), (3, "pkflash_freeze")]);

    let agent = &mut config::agent("ness_pkflash_rising");
    acmd::install_rising(agent);
    agent.install();

    let agent = &mut config::agent("ness_pkflash_freeze");
    acmd::install_freeze(agent);
    agent.install();
}
