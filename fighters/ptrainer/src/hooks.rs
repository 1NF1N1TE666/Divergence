// hook for the mon_lock edit, shared by all three Pokemon. the swap itself is refused as down special is asked for
// (general_statuses/refused_specials.rs)
use super::*;

// a Pokemon's death telling the trainer to send the next one (main 0xf96330)
#[skyline::hook(offset = 0xf96330)]
unsafe fn pokemon_death_change(vtable: u64, fighter: &mut Fighter) {
    if !config::has_edit(fighter.battle_object.module_accessor, "mon_lock") {
        original!()(vtable, fighter);
    }
}

pub fn install() {
    skyline::install_hooks!(pokemon_death_change);
}
