// Toon Link's bombs for his customs. a bomb is an item anyone can grab: customs 2 and 3 pull out Dionysus clones of it
// (item_params.rs), so a bomb stays the custom it was pulled out as. its code always reads row 0 of
// param_toonlinkbomb (vl.prc), so the hooks here move that list to the clone's row while a bomb's own code runs
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::A64HookFunction;

// what the explosion does for customs 2 and 3: damage, angle, knockback growth, base knockback, size
const BLASTS: [(f32, i32, i32, i32, f32); 2] = [
    (1.05, 50, 200, 75, 14.0),
    (10.5, 80, 75, 55, 17.0),
];

// the explosion: its hitbox is in the bomb's script, the same for every row, so the customs' numbers go in here.
// Short-Fuse Bomb's bigger cloud is drawn over the bomb's own
unsafe fn bomb_attack(bomb: &mut BattleObjectModuleAccessor, row: usize, data: &mut smash_rs::app::AttackData) -> bool {
    if row == 0 || row > BLASTS.len() || StatusModule::status_kind(bomb) != *ITEM_STATUS_KIND_BORN {
        return true;
    }
    let (power, angle, growth, base, size) = BLASTS[row - 1];
    data.power = power;
    data.vector = angle;
    data.r_eff = growth;
    data.r_fix = 0;
    data.r_add = base;
    data.size = size;
    if row == 2 {
        let pos = *PostureModule::pos(bomb);
        EffectModule::req(bomb, Hash40::new("toonlink_bomb"), &pos, &Vector3f::zero(), 1.17, 0, -1, false, 0);
    }
    true
}

// Toon Link pulling out a bomb: its size. Link and Young Link share this. the item is behind the object's virtual at 0x38
#[skyline::hook(offset = 0xc2c5e0)]
unsafe fn bomb_spawn(object: *const usize, fighter: *mut BattleObjectModuleAccessor) -> u64 {
    let as_item: extern "C" fn(*const usize) -> *mut BattleObject = std::mem::transmute(*((*object + 0x38) as *const usize));
    let bomb = as_item(object);
    if (*bomb).kind as i32 != *ITEM_KIND_TOONLINKBOMB || utility::get_kind(&mut *fighter) != *FIGHTER_KIND_TOONLINK {
        return original!()(object, fighter);
    }
    let row = config::custom_number(fighter, Special::Down) as usize - 1;
    item_params::with_row(*ITEM_KIND_TOONLINKBOMB, row, || original!()(object, fighter))
}

// the bomb's size set again
#[skyline::hook(offset = 0xc2c6a0)]
unsafe fn bomb_scale(object: *const usize) -> u64 {
    let as_item: extern "C" fn(*const usize) -> *mut BattleObject = std::mem::transmute(*((*object + 0x38) as *const usize));
    item_params::with_item_row((*as_item(object)).module_accessor, || original!()(object))
}

// the bomb's throw speed
#[skyline::hook(offset = 0x165efb0)]
unsafe fn bomb_throw_speed(handler: u64, bomb: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*bomb).module_accessor, || original!()(handler, bomb, key, value))
}

// the bomb's own lua outside its statuses, in lua2cpp_item: (offset, its first instruction, so another game version's
// nro is left alone). the first answers to a hit and gets the bomb itself, the rest are closures that hold it
type BombNotify = unsafe extern "C" fn(&mut L2CAgentBase, u64, u64, u64) -> L2CValue;
type BombClosure = unsafe extern "C" fn(*const *mut L2CAgentBase, u64, u64, u64) -> L2CValue;
const NOTIFY: (usize, u32) = (0x844f90, 0xd10203ff);
const CLOSURES: [(usize, u32); 6] = [
    (0x848790, 0xd10103ff), (0x848be0, 0xd10103ff), (0x8488d0, 0xd10143ff),
    (0x848a60, 0xd10143ff), (0x848e90, 0xd10143ff), (0x849020, 0xd10143ff)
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
        kind: *ITEM_KIND_TOONLINKBOMB,
        owner: *FIGHTER_KIND_TOONLINK,
        special: Special::Down,
        clones: ["toonlinkbomb_time", "toonlinkbomb_short"],
        fighter: 0xa80,
        list: 0x248,
        row_size: 0x18,
        attack: Some(bomb_attack),
        update: None
    });
    skyline::install_hooks!(bomb_spawn, bomb_scale, bomb_throw_speed);
    skyline::nro::add_hook(nro_hook);
}
