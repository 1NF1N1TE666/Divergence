// hooks for the permanent Monado Arts, by edit or by mode: Shulk can't pick one from his neutral special. his native arts tick
// (main 0x11651e0) already refuses an art on cooldown and shows it grey, so a permanent art is always on cooldown, taps pass
// over it, and with all five permanent no pick starts. the tick works on Shulk's fighter object (boma at +0x20), or Kirby's
use super::*;
use crate::fighters::common::modes::monado_arts::{has_every_perma_art, has_perma_art, is_perma_art, next_free_art};

// each art's cooldown param, in the arts' order, which its cooldown frames (work ints) follow too
const COOLDOWN_PARAM: [u64; 5] = [
    hash40("unavailable_time_jump"),
    hash40("unavailable_time_speed"),
    hash40("unavailable_time_shield"),
    hash40("unavailable_time_buster"),
    hash40("unavailable_time_smash"),
];
const LAST_ART: usize = COOLDOWN_PARAM.len() - 1;

// shows an art on the HUD (main 0x116b610)
#[skyline::from_offset(0x116b610)]
extern "C" fn show_art_hud(object: u64, art: u32);

// the boma of the tick's fighter object
unsafe fn object_boma(object: u64) -> &'static mut BattleObjectModuleAccessor {
    &mut **((object + 0x20) as *const *mut BattleObjectModuleAccessor)
}

// the arts' cooldowns, each frame (main 0x1169600): a permanent art's starts over, so it never gets to its end
#[skyline::hook(offset = 0x1169600)]
unsafe fn shulk_arts_cooldown(object: u64) {
    original!()(object);
    let boma = object_boma(object);
    if !has_perma_art(boma) {
        return;
    }
    for (art, param) in COOLDOWN_PARAM.iter().enumerate() {
        if is_perma_art(boma, art) {
            let seconds = WorkModule::get_param_float(boma, hash40("param_special_n"), *param);
            boma.set_int((seconds * 60.0) as i32, *FIGHTER_SHULK_INSTANCE_WORK_ID_INT_SPECIAL_N_UNAVAILABLE_FRAME_JUMP + art as i32);
        }
    }
}

// a press of B with no pick open: the "status can start a pick" check (0x116a3d0) answers false with every art permanent
#[skyline::hook(offset = 0x116589c, inline)]
unsafe fn shulk_pick_start(ctx: &mut skyline::hooks::InlineCtx) {
    if has_every_perma_art(object_boma(ctx.registers[27].x())) {
        ctx.registers[0].set_x(0);
    }
}

// a pick just opened, on Jump: moves it to the first art that isn't permanent
#[skyline::hook(offset = 0x116897c, inline)]
unsafe fn shulk_pick_first(ctx: &mut skyline::hooks::InlineCtx) {
    let object = ctx.registers[27].x();
    let boma = object_boma(object);
    if !is_perma_art(boma, 0) {
        return;
    }
    if let Some(art) = next_free_art(boma, LAST_ART) {
        boma.set_int(art as i32, *FIGHTER_SHULK_INSTANCE_WORK_ID_INT_SPECIAL_N_TYPE_SELECT);
        show_art_hud(object, art as u32);
    }
}

// a tap, just before it moves the pick one art on: puts it right before the next art that isn't permanent
#[skyline::hook(offset = 0x1165ce0, inline)]
unsafe fn shulk_pick_next(ctx: &mut skyline::hooks::InlineCtx) {
    let boma = object_boma(ctx.registers[27].x());
    if !has_perma_art(boma) {
        return;
    }
    // past the last art = none
    let selected = (boma.get_int(*FIGHTER_SHULK_INSTANCE_WORK_ID_INT_SPECIAL_N_TYPE_SELECT) as usize).min(LAST_ART);
    if let Some(art) = next_free_art(boma, selected) {
        boma.set_int(((art + LAST_ART) % COOLDOWN_PARAM.len()) as i32, *FIGHTER_SHULK_INSTANCE_WORK_ID_INT_SPECIAL_N_TYPE_SELECT);
    }
}

pub fn install() {
    skyline::install_hooks!(shulk_arts_cooldown, shulk_pick_start, shulk_pick_first, shulk_pick_next);
}
