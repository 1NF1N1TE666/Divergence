// Young Link's bombs for his customs. a bomb is an item anyone can grab: each custom pulls out a Dionysus clone of it
// (item_params.rs), so a bomb stays the custom it was pulled out as. its code always reads row 0 of
// param_linkbomb (vl.prc), so the hooks here move that list to the clone's row while a bomb's own code runs.
// its size and throw speed are read by code it shares with Toon Link's bomb, hooked in his hooks.rs
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::A64HookFunction;

// what the explosion does for customs 2 to 5: damage of each hit, then the last hit's angle, knockback growth,
// base knockback, size and hitlag
const BLASTS: [(f32, i32, i32, i32, f32, f32); 4] = [
    (0.5, 45, 131, 85, 8.75, 0.5),
    (5.0, 75, 93, 56, 10.6, 0.5),
    (3.2, 70, 95, 35, 6.75, 1.25),
    (2.0, 270, 110, 5, 3.1, 0.5),
];

// the explosion: its two hits are in the bomb's script, the same for every row, so the customs' numbers go in here. the
// first hit only holds the victim for the last, so it keeps its knockback. Short-Fuse Bomb's bigger cloud, Giant Bomb's and
// Meteor Bomb's red one are drawn over the bomb's own
unsafe fn bomb_attack(bomb: &mut BattleObjectModuleAccessor, row: usize, data: &mut smash_rs::app::AttackData) -> bool {
    if row == 0 || row > BLASTS.len() || StatusModule::status_kind(bomb) != *ITEM_STATUS_KIND_BORN {
        return true;
    }
    let (power, angle, growth, base, size, hitlag) = BLASTS[row - 1];
    data.power = power;
    data.size = size;
    data.stop_frame = hitlag;
    if data.vector == 367 {
        if row != 1 {
            let (name, size) = [("sys_bomb_b", 1.3), ("sys_bomb_b", 1.1), ("younglink_bomb_red", 0.6)][row - 2];
            let pos = *PostureModule::pos(bomb);
            EffectModule::req(bomb, Hash40::new(name), &pos, &Vector3f::zero(), size, 0, -1, false, 0);
        }
        return true;
    }
    data.vector = angle;
    data.r_eff = growth;
    data.r_fix = 0;
    data.r_add = base;
    true
}

// the bomb's own lua outside its statuses, in lua2cpp_item: (offset, its first instruction, so another game version's
// nro is left alone). the first answers to a hit and gets the bomb itself, the rest are closures that hold it
type BombNotify = unsafe extern "C" fn(&mut L2CAgentBase, u64, u64, u64) -> L2CValue;
type BombClosure = unsafe extern "C" fn(*const *mut L2CAgentBase, u64, u64, u64) -> L2CValue;
const NOTIFY: (usize, u32) = (0x87ab60, 0xd10203ff);
const CLOSURES: [(usize, u32); 6] = [
    (0x87e360, 0xd10103ff), (0x87e7b0, 0xd10103ff), (0x87e4a0, 0xd10143ff),
    (0x87e630, 0xd10143ff), (0x87ea60, 0xd10143ff), (0x87ebf0, 0xd10143ff)
];
static mut ORIGINAL_NOTIFY: Option<BombNotify> = None;
static mut ORIGINALS: [Option<BombClosure>; 6] = [None; 6];

unsafe extern "C" fn bomb_notify(bomb: &mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
    item_params::with_item_row(bomb.module_accessor, || ORIGINAL_NOTIFY.unwrap()(bomb, a, b, c))
}

unsafe extern "C" fn bomb_closure<const INDEX: usize>(closure: *const *mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
    let bomb = &*(*closure.add(1));
    item_params::with_item_row(bomb.module_accessor, || ORIGINALS[INDEX].unwrap()(closure, a, b, c))
}

// hooks them once the item nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name != "item" {
        return;
    }
    unsafe {
        let base = (*info.module.ModuleObject).module_base as usize;
        if *((base + NOTIFY.0) as *const u32) == NOTIFY.1 {
            A64HookFunction((base + NOTIFY.0) as *const _, bomb_notify as *const _, &raw mut ORIGINAL_NOTIFY as *mut _);
        }
        let hooks: [BombClosure; 6] = [bomb_closure::<0>, bomb_closure::<1>, bomb_closure::<2>, bomb_closure::<3>, bomb_closure::<4>, bomb_closure::<5>];
        for (index, (offset, word)) in CLOSURES.iter().enumerate() {
            if *((base + offset) as *const u32) == *word {
                A64HookFunction((base + offset) as *const _, hooks[index] as *const _, &raw mut ORIGINALS[index] as *mut _);
            }
        }
    }
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_YOUNGLINKBOMB,
        owner: *FIGHTER_KIND_YOUNGLINK,
        special: Special::Down,
        clones: &["younglinkbomb_time", "younglinkbomb_short", "younglinkbomb_giant", "younglinkbomb_meteor"],
        fighter: 0x578,
        list: 0x218,
        row_size: 0x18,
        attack: Some(bomb_attack),
        update: None
    });
    skyline::nro::add_hook(nro_hook);
}
