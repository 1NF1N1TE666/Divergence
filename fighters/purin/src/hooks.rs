// Jigglypuff's game hooks: no critical zoom on Wakie Wakie.

use super::*;

// claude code: Wakie Wakie (Sm4sh custom Lw3) has no critical zoom. Jigglypuff's on-attack (main 13.0.4
// @0xfdf990) calls the critical-zoom function on every hit in SPECIAL_LW, whatever param_special_lw says,
// so Wakie Wakie's windbox set the zoom off. Here the call is skipped while Wakie Wakie is the down special.
#[skyline::hook(offset = 0x696720)]
unsafe fn purin_wakie_call_critical(boma: *mut BattleObjectModuleAccessor, log: u64, kind: i32, param_struct: u64, a: i32, b: i32, c: i32, d: i32, e: i32) -> u64 {
    if utility::get_kind(&mut *boma) == *FIGHTER_KIND_PURIN
        && StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_SPECIAL_LW
        && config::custom_number(boma, Special::Down) == 3 {
        return 0;
    }
    original!()(boma, log, kind, param_struct, a, b, c, d, e)
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(purin_wakie_call_critical);
}
