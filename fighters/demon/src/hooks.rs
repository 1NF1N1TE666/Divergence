// hook for Kazuya's no_rage edit
use super::*;

// Kazuya's Rage going on or off, its flag, effects and colors at once (main 0x931ac0)
#[skyline::hook(offset = 0x931ac0)]
unsafe fn demon_set_rage(boma: *mut BattleObjectModuleAccessor, enable: bool) {
    if enable && config::has_lone_edit(boma, "no_rage", "perma_rage") {
        return;
    }
    original!()(boma, enable)
}

pub fn install() {
    skyline::install_hooks!(demon_set_rage);
}
