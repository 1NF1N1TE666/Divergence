// hook for Joker's no_arsene edit
use super::*;

// every gain of the Rebellion Gauge but a lost stock's (main 0xb30c50, FighterSpecializer_Jack::add_rebel_gauge). it calls Arsene too
#[skyline::hook(offset = 0xb30c50)]
unsafe fn jack_add_rebel_gauge(boma: *mut BattleObjectModuleAccessor, entry: FighterEntryID, amount: f32) {
    let amount = if config::has_lone_edit(boma, "no_arsene", "perma_arsene") { amount.min(0.0) } else { amount };
    original!()(boma, entry, amount)
}

pub fn install() {
    skyline::install_hooks!(jack_add_rebel_gauge);
}
