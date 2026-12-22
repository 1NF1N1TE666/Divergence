// hooks for the mon_lock edit, shared by all three Pokemon
use super::*;

// the module accessor of a fighter or weapon object
unsafe fn boma_of(object: *const u8) -> *mut BattleObjectModuleAccessor {
    *(object.add(0x20) as *const *mut BattleObjectModuleAccessor)
}

// the trainer swapping Pokemon (main 0x34cedf0, WeaponSpecializer_PTrainerPTrainer::request_change_pokemon): 0 is no swap
#[skyline::hook(offset = 0x34cedf0)]
unsafe fn ptrainer_request_change(trainer: *const u8) -> u64 {
    if config::has_edit(boma_of(trainer), "mon_lock") { 0 } else { original!()(trainer) }
}

// a Pokemon's death telling the trainer to send the next one (main 0xf96330)
#[skyline::hook(offset = 0xf96330)]
unsafe fn pokemon_death_change(vtable: u64, fighter: *const u8) {
    if !config::has_edit(boma_of(fighter), "mon_lock") {
        original!()(vtable, fighter);
    }
}

pub fn install() {
    skyline::install_hooks!(ptrainer_request_change, pokemon_death_change);
}
