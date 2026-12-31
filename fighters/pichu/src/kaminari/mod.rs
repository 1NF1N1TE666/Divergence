// Pichu's Thunder bolt article: installs its scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_PICHU, "pichu", *WEAPON_KIND_PICHU_KAMINARI, Special::Down, &[(3, "kaminari_c3")]);

    let agent = &mut config::agent("pichu_kaminari_c3");
    acmd::install_c3(agent);
    agent.install();
}
