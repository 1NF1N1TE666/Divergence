// Pac-Man's customs outside his scripts. the fruits are items anyone can catch: customs 2 and 3 throw Dionysus clones
// of them (item_params.rs), so a fruit stays the custom it was thrown as. each fruit's code reads row 0 of its own list
// (vl.prc), so the hooks here move that list to the clone's row
use super::*;
use config::Special;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::InlineCtx;

// a fruit's hit: damage, angle, knockback growth, base knockback, size, hitlag, sdi, frames between rehits (0 = one hit)
type FruitHit = (f32, i32, i32, i32, f32, f32, f32, u32);

// one fruit: kind, its list, the size of a row, the clones' names, and the hits of customs 2 and 3
type Fruit = (LuaConst, usize, usize, &'static [&'static str], [FruitHit; 2]);
const FRUITS: [Fruit; 8] = [
    (ITEM_KIND_PACMANCHERRY, 0xf0, 0x28, &["pacmancherry_freaky", "pacmancherry_lazy"],
        [(2.15, 120, 71, 41, 3.5, 1.0, 1.0, 0), (2.15, 55, 71, 41, 3.0, 1.0, 1.0, 0)]),
    (ITEM_KIND_PACMANSTRAWBERRY, 0x108, 0x28, &["pacmanstrawberry_freaky", "pacmanstrawberry_lazy"],
        [(4.0, 150, 70, 41, 3.0, 1.0, 1.0, 0), (5.0, 55, 71, 41, 3.0, 1.3, 1.0, 0)]),
    (ITEM_KIND_PACMANORANGE, 0x120, 0x20, &["pacmanorange_freaky", "pacmanorange_lazy"],
        [(1.875, 45, 60, 51, 3.0, 0.8, 1.0, 0), (7.5, 70, 53, 51, 3.0, 1.5, 1.0, 0)]),
    (ITEM_KIND_PACMANAPPLE, 0x138, 0x28, &["pacmanapple_freaky", "pacmanapple_lazy"],
        [(9.5, 65, 73, 61, 3.0, 1.0, 1.0, 0), (9.5, 80, 91, 61, 3.0, 1.0, 1.0, 0)]),
    (ITEM_KIND_PACMANMELON, 0x150, 0x28, &["pacmanmelon_freaky", "pacmanmelon_lazy"],
        [(13.0, 55, 94, 39, 3.8, 1.2, 1.0, 0), (12.0, 60, 94, 39, 3.8, 1.0, 1.0, 0)]),
    (ITEM_KIND_PACMANBOSS, 0x168, 0x38, &["pacmanboss_freaky", "pacmanboss_lazy"],
        [(7.0, 80, 42, 75, 4.0, 0.5, 0.5, 20), (3.0, 100, 36, 60, 4.0, 0.8, 1.0, 24)]),
    (ITEM_KIND_PACMANBELL, 0x180, 0x34, &["pacmanbell_freaky", "pacmanbell_lazy"],
        [(5.625, 80, 27, 112, 4.7, 1.0, 1.0, 25), (9.375, 55, 60, 72, 3.0, 1.0, 1.0, 0)]),
    (ITEM_KIND_PACMANKEY, 0x198, 0x24, &["pacmankey_freaky", "pacmankey_lazy"],
        [(10.67, 260, 77, 32, 2.2, 1.5, 1.0, 0), (10.67, 33, 46, 84, 3.5, 1.0, 1.0, 60)]),
];

// a fruit's hitbox is in its script, the same for every row, so the customs' numbers go in here
unsafe fn fruit_attack(fruit: &mut BattleObjectModuleAccessor, row: usize, data: &mut smash_rs::app::AttackData) -> bool {
    let kind = utility::get_kind(fruit);
    if let (1..=2, Some(found)) = (row, FRUITS.iter().find(|found| *found.0 == kind)) {
        let (power, angle, growth, base, size, hitlag, sdi, rehit) = found.4[row - 1];
        data.power = power;
        data.vector = angle;
        data.r_eff = growth;
        data.r_fix = 0;
        data.r_add = base;
        data.size = size;
        data.stop_frame = hitlag;
        data.stop_delay = sdi;
        data.serial_hit_frame = rehit;
    }
    true
}

// a fruit's numbers, asked for one by one
macro_rules! fruit_params {
    ($($name:ident = $offset:expr),*) => {
        $(#[skyline::hook(offset = $offset)]
        unsafe fn $name(handler: u64, fruit: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
            item_params::with_item_row((*fruit).module_accessor, || original!()(handler, fruit, key, value))
        })*
    };
}
fruit_params!(
    cherry_params = 0x1664b40, strawberry_params = 0x1667f00, orange_params = 0x1667220, apple_params = 0x1662030,
    melon_params = 0x1666550, boss_params = 0x1663ad0, bell_params = 0x1662d00, key_params = 0x1665850
);

// the Galaxian's turn and the bell's drop, every frame
macro_rules! fruit_frame {
    ($($name:ident = $offset:expr),*) => {
        $(#[skyline::hook(offset = $offset)]
        unsafe fn $name(handler: u64, fruit: *mut BattleObject, a: u64, b: u64) -> u64 {
            item_params::with_item_row((*fruit).module_accessor, || original!()(handler, fruit, a, b))
        })*
    };
}
fruit_frame!(boss_frame = 0x1663c20, bell_frame = 0x1662e80);

// a fruit leaving a hand: its speed
macro_rules! fruit_throw {
    ($($name:ident = $offset:expr),*) => {
        $(#[skyline::hook(offset = $offset)]
        unsafe fn $name(handler: u64, fruit: *mut BattleObjectModuleAccessor, a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> u64 {
            item_params::with_item_row(fruit, || original!()(handler, fruit, a, b, c, d, e, f))
        })*
    };
}
fruit_throw!(
    cherry_throw = 0x1665070, strawberry_throw = 0x1668430, orange_throw = 0x1667720, apple_throw = 0x1662560,
    melon_throw = 0x1666a80, boss_throw = 0x1664390, bell_throw = 0x16633b0, key_throw = 0x1665d50
);

// claude code: On-Fire Hydrant about to shoot. the game still has a sign for custom 2 here, but its effect is not in
// Ultimate, so x23 (the effect's hash) becomes the hydrant's flame
#[skyline::hook(offset = 0x3480ad8, inline)]
unsafe fn hydrant_sign(ctx: &mut InlineCtx) {
    ctx.registers[23].set_x(hash40("pacman_fireplug_flame"));
}

// claude code: On-Fire Hydrant's shot. the game starts its water here (x22 = the shot), so x1 (the effect's hash) becomes
// the flame at the hole
#[skyline::hook(offset = 0x3485d90, inline)]
unsafe fn hydrant_shot(ctx: &mut InlineCtx) {
    if config::custom_number(ctx.registers[22].x() as *mut BattleObjectModuleAccessor, Special::Down) == 2 {
        ctx.registers[1].set_x(hash40("pacman_fireplug_flame"));
    }
}

pub fn install() {
    for (kind, list, row_size, clones, _) in FRUITS {
        item_params::register(ItemRows {
            kind: *kind,
            owner: *FIGHTER_KIND_PACMAN,
            special: Special::Neutral,
            clones,
            fighter: 0xc78,
            list,
            row_size,
            attack: Some(fruit_attack),
            update: None
        });
    }
    skyline::install_hooks!(
        cherry_params, strawberry_params, orange_params, apple_params, melon_params, boss_params, bell_params, key_params,
        boss_frame, bell_frame,
        cherry_throw, strawberry_throw, orange_throw, apple_throw, melon_throw, boss_throw, bell_throw, key_throw,
        hydrant_sign, hydrant_shot
    );
}
