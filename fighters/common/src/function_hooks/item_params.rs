// claude code: item customs. some fighters' items (Wii Fit Trainer's ball, Toon Link's bombs) are Dionysus clones of the
// vanilla item for their customs. the game spawns them its own way: only the kind it asks for is swapped, so a clone
// is still the same item with a name of its own. the clone tells which custom an item is, whoever holds it later.
// these items read their numbers from a vl.prc list that always answers with row 0. while such an item's own code
// runs, the list is pointed at its custom's row, so its numbers come from the usual vl.prcxml rows. without Dionysus
// there are no clones, and an item goes by the custom its owner plays. each fighter registers its item in its hooks.rs
use super::*;
use config::Special;
use dionysus_api::ItemCloneRegistration;
use skyline::hooks::{getRegionAddress, Region};

// one item kind, whose special makes it, and where its list sits in memory
pub struct ItemRows {
    pub kind: i32,
    pub owner: i32,
    pub special: Special,
    // the clones' names, for customs 2, 3 and on
    pub clones: &'static [&'static str],
    // the fighter's params in FighterParamAccessor2, the list in those, and the size of one row (0 = the item has no list)
    pub fighter: usize,
    pub list: usize,
    pub row_size: usize,
    // changes an attack the item makes, given its row, or answers false to not make it. for hitboxes that are not in
    // the list
    pub attack: Option<unsafe fn(&mut BattleObjectModuleAccessor, usize, &mut smash_rs::app::AttackData) -> bool>,
    // runs after the item's status each frame, given its row
    pub update: Option<unsafe fn(&mut BattleObjectModuleAccessor, usize)>
}

// every registered item, and its clones' kinds if Dionysus took them
static mut ITEMS: Vec<(ItemRows, Option<Vec<i32>>)> = Vec::new();

// the row of the item being made. it only becomes a clone once it is built
static mut SPAWN_ROW: usize = 0;

// true while a list is already moved (an item's spawn also runs its lua)
static mut ROW_IS_SET: bool = false;

// adds an item and its clones, from its fighter's install
pub fn register(item: ItemRows) {
    let clones: Result<Vec<i32>, _> = item.clones.iter().map(|name| dionysus_api::allocate_item(&ItemCloneRegistration::new(0, item.kind, name, name))).collect();
    let kinds = match clones {
        Ok(kinds) => Some(kinds),
        Err(error) => {
            println!("[Divergence] item clones {:?} refused: {:?}", item.clones, error);
            None
        }
    };
    unsafe {
        ITEMS.push((item, kinds));
    }
}

// the row of the custom this object plays, if it is the item's fighter
unsafe fn owner_row(item: &ItemRows, owner: u32) -> usize {
    if !sv_battle_object::is_active(owner) {
        return 0;
    }
    let fighter = sv_battle_object::module_accessor(owner);
    if smash::app::utility::get_category(&mut *fighter) != *BATTLE_OBJECT_CATEGORY_FIGHTER
    || smash::app::utility::get_kind(&mut *fighter) != item.owner {
        return 0;
    }
    config::custom_number(fighter, item.special) as usize - 1
}

// a registered item and its row (0 = the usual one). None for anything else
unsafe fn row_of(object: *mut BattleObjectModuleAccessor) -> Option<(&'static ItemRows, usize)> {
    if smash::app::utility::get_category(&mut *object) != *BATTLE_OBJECT_CATEGORY_ITEM {
        return None;
    }
    let kind = smash::app::utility::get_kind(&mut *object);
    let (item, clones) = ITEMS.iter().find(|(item, _)| item.kind == kind)?;
    let row = match clones {
        Some(clones) => {
            let clone = dionysus_api::item_kind_from_boma(object as *const _);
            match clones.iter().position(|kind| *kind == clone) {
                Some(index) => {
                    SPAWN_ROW = 0;
                    index + 1
                },
                None => SPAWN_ROW
            }
        },
        None => owner_row(item, lua_bind::Item::owner_id((*object).object() as *mut BattleObject as *mut smash::app::Item) as u32)
    };
    Some((item, row))
}

// an item about to be made: asks for the clone of the custom its maker plays. x1 is the game's order for the item, with
// the kind at + 0x20 and the maker's id at + 0x24
unsafe fn swap_kind(ctx: &mut skyline::hooks::InlineCtx) {
    let order = ctx.registers[1].x() as *mut i32;
    if let Some((item, Some(clones))) = ITEMS.iter().find(|(item, _)| item.kind == *order.add(8)) {
        SPAWN_ROW = owner_row(item, *order.add(9) as u32);
        if SPAWN_ROW != 0 && SPAWN_ROW <= clones.len() {
            *order.add(8) = clones[SPAWN_ROW - 1];
        }
    }
}

// the two places a fighter's article makes its item
#[skyline::hook(offset = 0x3a5e74, inline)]
unsafe fn article_item_spawn(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

#[skyline::hook(offset = 0x3a6ecc, inline)]
unsafe fn article_item_spawn_have(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

// Pac-Man making the fruit he holds
#[skyline::hook(offset = 0xe2b218, inline)]
unsafe fn pacman_fruit_spawn(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

// an item made by a fighter's status (R.O.B. firing his gyro)
#[skyline::hook(offset = 0x2284384, inline)]
unsafe fn status_item_spawn(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

// this object's row (0 = the usual one), for a hook that moves a row pointer itself
pub unsafe fn item_row(object: *mut BattleObjectModuleAccessor) -> usize {
    row_of(object).map_or(0, |(_, row)| row)
}

// true while a list is already moved, so its first row is the custom's
pub unsafe fn row_is_set() -> bool {
    ROW_IS_SET
}

// runs a piece of game code with the list of an item kind starting at this row
pub unsafe fn with_row<T>(kind: i32, row: usize, run: impl FnOnce() -> T) -> T {
    let item = match ITEMS.iter().find(|(item, _)| item.kind == kind) {
        Some((item, _)) if row != 0 && !ROW_IS_SET && item.row_size != 0 => item,
        _ => return run()
    };
    let accessor = *((getRegionAddress(Region::Text) as usize + 0x52bc3b0) as *const usize);
    let list = (*((accessor + item.fighter) as *const usize) + item.list) as *mut [usize; 2];
    let [first, end] = *list;
    if first + (row + 1) * item.row_size > end {
        return run();
    }
    ROW_IS_SET = true;
    (*list)[0] = first + row * item.row_size;
    let result = run();
    (*list)[0] = first;
    ROW_IS_SET = false;
    result
}

// the same for a piece of this item's own code. anything else just runs
pub unsafe fn with_item_row<T>(object: *mut BattleObjectModuleAccessor, run: impl FnOnce() -> T) -> T {
    match row_of(object) {
        Some((item, row)) => with_row(item.kind, row, run),
        None => run()
    }
}

// lets a registered item change the attack it is about to make, false if it makes none (attack.rs)
pub unsafe fn item_attack(boma: &mut BattleObjectModuleAccessor, data: &mut smash_rs::app::AttackData) -> bool {
    match row_of(boma) {
        Some((ItemRows { attack: Some(attack), .. }, row)) => attack(boma, row, data),
        _ => true
    }
}

// an item's lua status, every frame, at its end and at its start. the module's owner is at + 8
#[skyline::hook(offset = 0x161b780)]
unsafe fn item_status_exec(module: *const *mut BattleObjectModuleAccessor, rate: f32) -> u64 {
    let object = *module.add(1);
    let result = with_item_row(object, || original!()(module, rate));
    if let Some((ItemRows { update: Some(update), .. }, row)) = row_of(object) {
        update(&mut *object, row);
    }
    result
}

#[skyline::hook(offset = 0x161bc70)]
unsafe fn item_status_end(module: *const *mut BattleObjectModuleAccessor) -> u64 {
    with_item_row(*module.add(1), || original!()(module))
}

#[skyline::hook(offset = 0x161bd60)]
unsafe fn item_status_start(module: *const *mut BattleObjectModuleAccessor) -> u64 {
    with_item_row(*module.add(1), || original!()(module))
}

pub fn install() {
    skyline::install_hooks!(
        article_item_spawn,
        article_item_spawn_have,
        status_item_spawn,
        pacman_fruit_spawn,
        item_status_exec,
        item_status_end,
        item_status_start
    );
}
