// Cloud's game hooks: the no_limit edit, and Limit's hit zoom
use super::*;
use config::Param::{Float, Int};

// every gain of Limit: hits, damage and charging (main 0x8dc160)
#[skyline::hook(offset = 0x8dc160)]
unsafe fn cloud_add_limit(amount: f32, boma: *mut BattleObjectModuleAccessor, is_charge: bool) {
    let amount = if config::has_lone_edit(boma, "no_limit", "perma_limit") { amount.min(0.0) } else { amount };
    original!()(amount, boma, is_charge)
}

// the param list and row of the hit zoom being made
static mut ZOOM_ROW: (u64, i32) = (0, 0);

// claude code: Limit's hit zoom (Cross Slash, Climhazzard). the game reads critical_* straight from vl.prc's row, past
// the get_param hooks, and that row is zeros. so this notes which list and row it asks for (main 0x695f20's arguments)...
#[skyline::hook(offset = 0x695f70, inline)]
unsafe fn cloud_zoom_row(ctx: &skyline::hooks::InlineCtx) {
    ZOOM_ROW = (ctx.registers[4].x(), (ctx.registers[5].x() >> 32) as i32);
}

// ...and this puts params::LIMIT's values over what was read, just before the zoom is made (main 0x6ad9b0)
#[skyline::hook(offset = 0x696474, inline)]
unsafe fn cloud_zoom_values(ctx: &mut skyline::hooks::InlineCtx) {
    let boma = ctx.registers[19].x() as *mut BattleObjectModuleAccessor;
    let (list, row) = ZOOM_ROW;
    if row == 0 || utility::get_kind(&mut *boma) != *FIGHTER_KIND_CLOUD {
        return;
    }
    let value = |field: u64| config::stance_value(boma, |_| row, list, field);
    if let Some(Int(frame)) = value(hash40("critical_frame")) {
        ctx.registers[2].set_w(frame as u32);
    }
    if let Some(Int(slow_rate)) = value(hash40("critical_slow_rate")) {
        ctx.registers_f[0].set_s(slow_rate as f32);
    }
    if let Some(Float(zoom_rate)) = value(hash40("critical_zoom_rate")) {
        ctx.registers_f[1].set_s(zoom_rate);
    }
    if let Some(Int(zoom_in_frame)) = value(hash40("critical_zoom_in_frame")) {
        ctx.registers[27].set_w(zoom_in_frame as u32);
    }
    if let Some(Int(bg_only_frame)) = value(hash40("critical_bg_only_frame")) {
        ctx.registers[8].set_w(bg_only_frame as u32);
    }
    if let Some(Int(one_on_one)) = value(hash40("critical_1_on_1")) {
        ctx.registers[23].set_w((one_on_one == 1) as u32);
    }
}

pub fn install() {
    skyline::install_hooks!(cloud_add_limit, cloud_zoom_row, cloud_zoom_values);
}
