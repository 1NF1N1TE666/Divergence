// Daisy's turnips for her customs, the same way as Peach's (peach/src/hooks.rs, which also has the hook for the pull)
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use config::Special;

// Daisy's turnip's numbers: throw speed, fall, bounce, and what its speed adds to the damage
#[skyline::hook(offset = 0x165c0c0)]
unsafe fn daisy_turnip_params(handler: u64, turnip: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*turnip).module_accessor, || original!()(handler, turnip, key, value))
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_DAISYDAIKON,
        owner: *FIGHTER_KIND_DAISY,
        special: Special::Down,
        clones: &["daisydaikon_light", "daisydaikon_heavy"],
        fighter: 0x380,
        list: 0x158,
        row_size: 0x60,
        attack: None,
        update: None
    });
    skyline::install_hooks!(daisy_turnip_params);
}
