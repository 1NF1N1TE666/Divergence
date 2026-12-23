// hook for Cloud's no_limit edit
use super::*;

// every gain of Limit: hits, damage and charging (main 0x8dc160)
#[skyline::hook(offset = 0x8dc160)]
unsafe fn cloud_add_limit(amount: f32, boma: *mut BattleObjectModuleAccessor, is_charge: bool) {
    let amount = if config::has_lone_edit(boma, "no_limit", "perma_limit") { amount.min(0.0) } else { amount };
    original!()(amount, boma, is_charge)
}

pub fn install() {
    skyline::install_hooks!(cloud_add_limit);
}
