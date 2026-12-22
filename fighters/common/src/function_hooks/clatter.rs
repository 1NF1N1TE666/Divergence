// claude code: no mashing. every timed hold on a fighter (grabs, command grabs, sleep, bury, freeze...) is a clatter timer
// in ControlModule, so one hook on its start covers them all, slotted movesets included
use super::*;

// FighterControlModuleImpl's start_clatter. `recovery` comes off the timer every frame, `mash` with every mashed input. mash
// always goes; half of it is added to the recovery, except in a grab, where the opponent is linked to whoever holds them
#[skyline::hook(offset = 0x6b9150)]
unsafe fn start_clatter_divergence(module: u64, time: f32, recovery: f32, mash: f32, team: i8, index: i32, arg7: bool, arg8: bool) {
    let boma = *(module as *mut *mut BattleObjectModuleAccessor).add(1);
    let recovery = if LinkModule::is_link(boma, *LINK_NO_CAPTURE) { recovery } else { recovery + mash * 0.5 };
    original!()(module, time, recovery, 0.0, team, index, arg7, arg8)
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(start_clatter_divergence);
}
