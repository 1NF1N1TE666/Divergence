// hook for Hero's no_mana edit
use super::*;

// MP coming back, by time or on hit (main 0x853890, FighterSpecializer_Brave::add_sp)
#[skyline::hook(offset = 0x853890)]
unsafe fn brave_add_sp(fighter: &mut Fighter, amount: f32) {
    let amount = if config::has_lone_edit(fighter.battle_object.module_accessor, "no_mana", "perma_mana") { amount.min(0.0) } else { amount };
    original!()(fighter, amount)
}

pub fn install() {
    skyline::install_hooks!(brave_add_sp);
}
