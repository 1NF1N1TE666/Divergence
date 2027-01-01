// Counter Surge's dragon, which carries the blow: installs its crosses' scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_KAMUI, "kamui", *WEAPON_KIND_KAMUI_WATERDRAGON, Special::Down, &[(3, "waterdragon_c3"), (4, "waterdragon_c4"), (5, "waterdragon_c5"), (6, "waterdragon_c6"), (7, "waterdragon_c7"), (8, "waterdragon_c8"), (9, "waterdragon_c9")]);

    let agent = &mut config::agent("kamui_waterdragon_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c7");
    acmd::install_c7(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c8");
    acmd::install_c8(agent);
    agent.install();

    let agent = &mut config::agent("kamui_waterdragon_c9");
    acmd::install_c9(agent);
    agent.install();
}
