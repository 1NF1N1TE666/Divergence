// hooks for Lucario's max_aura edit
use super::*;

// vanilla's aurapower at its highest
const MAX_AURAPOWER: f32 = 1.67;

// the aurapower Lucario's damage and rank give him (main 0xc5c010)
#[skyline::hook(offset = 0xc5c010)]
unsafe fn lucario_aurapower(boma: *mut BattleObjectModuleAccessor) -> f32 {
    if config::has_edit(boma, "max_aura") { MAX_AURAPOWER } else { original!()(boma) }
}

// the same in a stamina match (main 0xc5be40), asked with the WorkModule
#[skyline::hook(offset = 0xc5be40)]
unsafe fn lucario_aurapower_stamina(work_module: *const *mut BattleObjectModuleAccessor) -> f32 {
    if config::has_edit(*work_module.add(1), "max_aura") { MAX_AURAPOWER } else { original!()(work_module) }
}

pub fn install() {
    skyline::install_hooks!(lucario_aurapower, lucario_aurapower_stamina);
}
