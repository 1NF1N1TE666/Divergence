// Lucario's Force Palm's burst: installs its scripts.
use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;
mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_LUCARIO, "lucario", *WEAPON_KIND_LUCARIO_QIGONG, Special::Side, &[(2, "qigong_advancing"), (3, "qigong_distant")]);

    let agent = &mut config::agent("lucario_qigong_advancing");
    acmd::install_advancing(agent);
    agent.install();

    let agent = &mut config::agent("lucario_qigong_distant");
    acmd::install_distant(agent);
    agent.install();
}
