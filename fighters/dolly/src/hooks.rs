// hook for Terry's perma_go edit
use super::*;

// whether Terry is hurt enough for GO! (main 0x971250). the game turns the state, its HUD and its sound on and off by it
#[skyline::hook(offset = 0x971250)]
unsafe fn dolly_can_go(work_module: *const *mut BattleObjectModuleAccessor, damage_module: u64) -> u64 {
    if config::has_edit(*work_module.add(1), "perma_go") { 1 } else { original!()(work_module, damage_module) }
}

pub fn install() {
    skyline::install_hooks!(dolly_can_go);
}
