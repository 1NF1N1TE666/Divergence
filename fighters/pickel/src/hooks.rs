// hooks for Steve's perma_<tool> edits, no crafting table, and his no_materials edit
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

// true when Steve can never have any material
pub unsafe fn has_no_materials(boma: *mut BattleObjectModuleAccessor) -> bool {
    config::has_lone_edit(boma, "no_materials", "perma_materials")
}

// what he starts and respawns with (main 0xf063a0). it tells the HUD too
#[skyline::hook(offset = 0xf063a0)]
unsafe fn pickel_set_material_num(boma: *mut BattleObjectModuleAccessor, material: i32, amount: i32) {
    let amount = if has_no_materials(boma) { 0 } else { amount };
    original!()(boma, material, amount)
}

// every gain: mining, and the iron a respawn tops up (main 0xf06570, FighterSpecializer_Pickel::add_material_num)
#[skyline::hook(offset = 0xf06570)]
unsafe fn pickel_add_material_num(boma: *mut BattleObjectModuleAccessor, material: i32, amount: i32) {
    let amount = if has_no_materials(boma) { amount.min(0) } else { amount };
    original!()(boma, material, amount)
}

pub fn install() {
    skyline::install_hooks!(pickel_create_table, pickel_rebirth_table, pickel_set_material_num, pickel_add_material_num);
}
