// claude code: no mashing. every timed hold on a fighter (grabs, command grabs, sleep, bury, freeze...) is a clatter timer
// in ControlModule, so one hook on its start covers them all, slotted movesets included
use super::*;

// FighterControlModuleImpl's start_clatter. `recovery` comes off the timer every frame and stays vanilla's, `mash` comes off with
// every mashed input and always goes
#[skyline::hook(offset = 0x6b9150)]
unsafe fn start_clatter_divergence(module: u64, time: f32, recovery: f32, _mash: f32, team: i8, index: i32, arg7: bool, arg8: bool) {
    original!()(module, time, recovery, 0.0, team, index, arg7, arg8)
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(start_clatter_divergence);
}
