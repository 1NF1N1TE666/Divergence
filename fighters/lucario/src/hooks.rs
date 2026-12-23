// hooks for Lucario's own Aura: his max_aura and min_aura edits, and the aura mode's options
use super::*;
use crate::fighters::common::modes::aura::fixed_aurapower;

// the aurapower Lucario's damage and rank give him (main 0xc5c010)
#[skyline::hook(offset = 0xc5c010)]
unsafe fn lucario_aurapower(boma: *mut BattleObjectModuleAccessor) -> f32 {
    if let Some(aura) = fixed_aurapower(boma) { aura } else { original!()(boma) }
}

// the same in a stamina match (main 0xc5be40), asked with the WorkModule
#[skyline::hook(offset = 0xc5be40)]
unsafe fn lucario_aurapower_stamina(work_module: *const *mut BattleObjectModuleAccessor) -> f32 {
    if let Some(aura) = fixed_aurapower(*work_module.add(1)) { aura } else { original!()(work_module) }
}

pub fn install() {
    skyline::install_hooks!(lucario_aurapower, lucario_aurapower_stamina);
}
