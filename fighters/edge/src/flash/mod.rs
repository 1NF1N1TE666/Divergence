// Scintilla's flash, which carries the blow: installs its crosses' scripts.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// installs this file's scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_EDGE, "edge", *WEAPON_KIND_EDGE_FLASH, Special::Down, &[(3, "flash_c3"), (4, "flash_c4"), (5, "flash_c5"), (6, "flash_c6"), (7, "flash_c7"), (8, "flash_c8"), (9, "flash_c9")]);

    let agent = &mut config::agent("edge_flash_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c7");
    acmd::install_c7(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c8");
    acmd::install_c8(agent);
    agent.install();

    let agent = &mut config::agent("edge_flash_c9");
    acmd::install_c9(agent);
    agent.install();
}
