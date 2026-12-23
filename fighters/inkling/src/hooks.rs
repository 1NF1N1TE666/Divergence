// hook for Inkling's perma_ink and no_ink edits
use super::*;

// every change to the ink, its HUD's included (main 0xb0e200, FighterSpecializer_Inkling::change_ink)
#[skyline::hook(offset = 0xb0e200)]
unsafe fn inkling_change_ink(fighter: &mut Fighter, ink: f32) {
    let boma = fighter.battle_object.module_accessor;
    let ink = if config::has_edit(boma, "perma_ink") {
        FighterSpecializer_Inkling::get_ink_max(fighter)
    } else if config::has_edit(boma, "no_ink") {
        0.0
    } else {
        ink
    };
    original!()(fighter, ink)
}

pub fn install() {
    skyline::install_hooks!(inkling_change_ink);
}
