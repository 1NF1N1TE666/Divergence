// Peach's turnips for her customs. customs 2 and 3 pull out Dionysus clones of the turnip (item_params.rs). its code
// always reads row 0 of param_peachdaikon (vl.prc), so the hooks here move that list to the clone's row
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use config::Special;

// Peach or Daisy pulling out a turnip: its face and damage are rolled in here. both fighters share this
#[skyline::hook(offset = 0xe8ab50)]
unsafe fn pull_turnip(object: *const usize, fighter: *mut BattleObjectModuleAccessor) -> u64 {
    let turnip = if utility::get_kind(&mut *fighter) == *FIGHTER_KIND_DAISY { *ITEM_KIND_DAISYDAIKON } else { *ITEM_KIND_PEACHDAIKON };
    let row = config::custom_number(fighter, Special::Down) as usize - 1;
    item_params::with_row(turnip, row, || original!()(object, fighter))
}

// Peach's turnip's numbers: throw speed, fall, bounce, and what its speed adds to the damage
#[skyline::hook(offset = 0x1668ea0)]
unsafe fn peach_turnip_params(handler: u64, turnip: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*turnip).module_accessor, || original!()(handler, turnip, key, value))
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_PEACHDAIKON,
        owner: *FIGHTER_KIND_PEACH,
        special: Special::Down,
        clones: &["peachdaikon_light", "peachdaikon_heavy"],
        fighter: 0x348,
        list: 0x158,
        row_size: 0x60,
        attack: None,
        update: None
    });
    skyline::install_hooks!(pull_turnip, peach_turnip_params);
}
