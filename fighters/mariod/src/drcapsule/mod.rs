// Dr. Mario's capsule article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_MARIOD, "mariod", *WEAPON_KIND_MARIOD_DRCAPSULE, Special::Neutral, &[(2, "drcapsule_fast"), (3, "drcapsule_mega")]);

    let agent = &mut config::agent("mariod_drcapsule_fast");
    acmd::install_fast(agent);
    agent.install();

    let agent = &mut config::agent("mariod_drcapsule_mega");
    acmd::install_mega(agent);
    agent.install();
}
