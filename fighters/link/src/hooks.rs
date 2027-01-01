// Link's Remote Bomb for his customs. a bomb is an item anyone can grab: each custom pulls out a Dionysus clone of it
// (item_params.rs), so a bomb stays the custom it was pulled out as. its lua reads row 0 of param_linkbomb (vl.prc),
// so that list is moved while the bomb's own code runs. three native readers it shares with Toon Link's bomb
// get their row pointer moved instead
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::{A64HookFunction, InlineCtx};

const ROW_SIZE: usize = 0x48;

// what the explosion does for customs 2 to 5: damage, angle, knockback growth, base knockback, size, hitlag
const BLASTS: [(f32, i32, i32, i32, f32, f32); 4] = [
    (11.2, 52, 106, 51, 12.6, 2.0),
    (7.0, 270, 124, 9, 5.74, 0.8),
    (1.75, 27, 306, 85, 16.3, 0.8),
    (17.5, 57, 76, 73, 19.8, 0.8),
];

// the explosion: its hitbox is in the bomb's script, the same for every row, so the customs' numbers go in here.
// Meteor Bomb's red blast and Short-Fuse Bomb's bigger one are drawn over the bomb's own
unsafe fn bomb_attack(bomb: &mut BattleObjectModuleAccessor, row: usize, data: &mut smash_rs::app::AttackData) -> bool {
    if row == 0 || row > BLASTS.len() || StatusModule::status_kind(bomb) != *ITEM_STATUS_KIND_BORN {
        return true;
    }
    let (power, angle, growth, base, size, hitlag) = BLASTS[row - 1];
    data.power = power;
    data.vector = angle;
    data.r_eff = growth;
    data.r_fix = 0;
    data.r_add = base;
    // the game scales a hitbox with its item. if this one is exempt, Giant Bomb's grows here by its item's share
    data.size = if row == 1 && data.no_scale { size * 2.5 } else { size };
    data.stop_frame = hitlag;
    if row == 2 || row == 4 {
        let pos = *PostureModule::pos(bomb);
        let (name, size) = if row == 2 { ("link_bomb_red", 1.0) } else { ("link_bomb", 1.4) };
        EffectModule::req(bomb, Hash40::new(name), &pos, &Vector3f::zero(), size, 0, -1, false, 0);
    }
    true
}

// moves the row pointer in x8 to the bomb's custom. anything but Link's bomb keeps its own
unsafe fn move_row(ctx: &mut InlineCtx, bomb: *mut BattleObject, row: usize) {
    if (*bomb).kind as i32 == *ITEM_KIND_LINKBOMB && !item_params::row_is_set() {
        ctx.registers[8].set_x(ctx.registers[8].x() + (row * ROW_SIZE) as u64);
    }
}

// Link pulling out a bomb: its size. x19 = the bomb, x20 = the fighter
#[skyline::hook(offset = 0xc2c65c, inline)]
unsafe fn linkbomb_spawn_size(ctx: &mut InlineCtx) {
    let fighter = ctx.registers[20].x() as *mut BattleObjectModuleAccessor;
    if utility::get_kind(&mut *fighter) == *FIGHTER_KIND_LINK {
        let row = config::custom_number(fighter, Special::Down) as usize - 1;
        move_row(ctx, ctx.registers[19].x() as *mut BattleObject, row);
    }
}

// the bomb's size set again. x0 = the bomb
#[skyline::hook(offset = 0xc2c6f8, inline)]
unsafe fn linkbomb_size(ctx: &mut InlineCtx) {
    let bomb = ctx.registers[0].x() as *mut BattleObject;
    move_row(ctx, bomb, item_params::item_row((*bomb).module_accessor));
}

// the bomb's throw speed. x1 = the bomb
#[skyline::hook(offset = 0x165f01c, inline)]
unsafe fn linkbomb_throw_speed(ctx: &mut InlineCtx) {
    let bomb = ctx.registers[1].x() as *mut BattleObject;
    move_row(ctx, bomb, item_params::item_row((*bomb).module_accessor));
}

// the bomb's own lua outside its statuses, in lua2cpp_item: (offset, its first instruction, so another game version's
// nro is left alone). the first answers to a hit and gets the bomb itself, the rest are closures that hold it
type BombNotify = unsafe extern "C" fn(&mut L2CAgentBase, u64, u64, u64) -> L2CValue;
type BombClosure = unsafe extern "C" fn(*const *mut L2CAgentBase, u64, u64, u64) -> L2CValue;
const NOTIFY: (usize, u32) = (0x6cd5a0, 0xd10543ff);
const CLOSURES: [(usize, u32); 6] = [
    (0x6d21b0, 0xd10103ff), (0x6d2600, 0xd10103ff), (0x6d22f0, 0xd10143ff),
    (0x6d2480, 0xd10143ff), (0x6d28b0, 0xd10143ff), (0x6d2a40, 0xd10143ff)
];
static mut ORIGINAL_NOTIFY: Option<BombNotify> = None;
static mut ORIGINALS: [Option<BombClosure>; 6] = [None; 6];

unsafe extern "C" fn linkbomb_notify(bomb: &mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
    item_params::with_item_row(bomb.module_accessor, || ORIGINAL_NOTIFY.unwrap()(bomb, a, b, c))
}

unsafe extern "C" fn linkbomb_closure<const INDEX: usize>(closure: *const *mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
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
            A64HookFunction((base + NOTIFY.0) as *const _, linkbomb_notify as *const _, &raw mut ORIGINAL_NOTIFY as *mut _);
        }
        let hooks: [BombClosure; 6] = [linkbomb_closure::<0>, linkbomb_closure::<1>, linkbomb_closure::<2>, linkbomb_closure::<3>, linkbomb_closure::<4>, linkbomb_closure::<5>];
        for (index, (offset, word)) in CLOSURES.iter().enumerate() {
            if *((base + offset) as *const u32) == *word {
                A64HookFunction((base + offset) as *const _, hooks[index] as *const _, &raw mut ORIGINALS[index] as *mut _);
            }
        }
    }
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_LINKBOMB,
        owner: *FIGHTER_KIND_LINK,
        special: Special::Down,
        clones: &["linkbomb_giant", "linkbomb_meteor", "linkbomb_time", "linkbomb_short"],
        fighter: 0xe0,
        list: 0x1a8,
        row_size: ROW_SIZE,
        attack: Some(bomb_attack),
        update: None
    });
    skyline::install_hooks!(linkbomb_spawn_size, linkbomb_size, linkbomb_throw_speed);
    skyline::nro::add_hook(nro_hook);
}
