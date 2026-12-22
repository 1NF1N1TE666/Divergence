// hooks for Steve's perma_<tool> edits: no crafting table
use super::*;

// the entry animation's table, shield + B's and the timed one (main 0xf052a0, FighterSpecializer_Pickel::create_table).
// a fighter reset's own (0xf03a14) comes before the slot is known, so opff.rs removes that one
#[skyline::hook(offset = 0xf052a0)]
unsafe fn pickel_create_table(boma: *mut BattleObjectModuleAccessor, pays: bool, is_timed: bool) {
    if opff::perma_tool(boma).is_none() {
        original!()(boma, pays, is_timed);
    }
}

// the table that comes with a respawn. x0 is "in the Home-Run Contest", where vanilla has no table; x26 is the boma
#[skyline::hook(offset = 0xf0a6c4, inline)]
unsafe fn pickel_rebirth_table(ctx: &mut skyline::hooks::InlineCtx) {
    if opff::perma_tool(ctx.registers[26].x() as *mut BattleObjectModuleAccessor).is_some() {
        ctx.registers[0].set_x(1);
    }
}

pub fn install() {
    skyline::install_hooks!(pickel_create_table, pickel_rebirth_table);
}
