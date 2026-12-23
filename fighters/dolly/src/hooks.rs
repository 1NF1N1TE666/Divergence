// hook for Terry's perma_go and no_go edits
use super::*;

// whether Terry is hurt enough for GO! (main 0x971250). the game turns the state, its HUD and its sound on and off by it
#[skyline::hook(offset = 0x971250)]
unsafe fn dolly_can_go(work_module: *const *mut BattleObjectModuleAccessor, damage_module: u64) -> u64 {
    let boma = *work_module.add(1);
    if config::has_edit(boma, "perma_go") {
        1
    } else if config::has_edit(boma, "no_go") {
        0
    } else {
        original!()(work_module, damage_module)
    }
}

pub fn install() {
    skyline::install_hooks!(dolly_can_go);
}
