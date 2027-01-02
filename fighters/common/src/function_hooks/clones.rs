// what the customs add: cloned articles and items, reflected hits, transplanted effects
use super::*;
use config::Special;
use skyline::hooks::{getRegionAddress, Region};
use dionysus_api::ItemCloneRegistration;

// claude code: article customs. a custom's projectile is a Dionysus clone of the vanilla article, with a name and scripts
// of its own ("mario_fireball_fast"). the game makes a fighter's articles once, as the fighter loads, and keeps them for
// the match: only the kind it asks for is swapped there, by what config.toml gives the costume slot. the clone sits in
// the vanilla article's place, so the fighter's statuses and scripts find it under the usual generate id, and no fighter
// loads more articles than in vanilla. the model, params and native code stay the vanilla article's. an article made by
// another article (Luma's Star Bits) is swapped at the same place, as its maker loads. a clone can also have a row of its
// own, next to the vanilla article (Mega Man's Hyper Bomb is made from his buster shot, which he still needs). Dionysus
// empties such rows for a vanilla fighter, so the row is filled again for the costume slots that use it

// one custom's clone
struct ArticleClone {
    owner: i32,
    article: i32,
    special: Special,
    number: u8,
    kind: i32
}

static mut CLONES: Vec<ArticleClone> = Vec::new();

// a custom's clone with a row of its own in the fighter's article table, and the row's index: its generate id
struct OwnArticle {
    clone: ArticleClone,
    index: usize
}

static mut OWN_ARTICLES: Vec<OwnArticle> = Vec::new();

// the article tables filled so far: the game's table, the clones filled in, the filled table
static mut FILLED: Vec<(usize, Vec<i32>, usize)> = Vec::new();

// a row of the game's article tables
#[repr(C)]
#[derive(Clone, Copy)]
struct ArticleRow {
    kind: i32,
    count: i32,
    callbacks: [usize; 2],
    flags: u64
}

// an added row's callbacks: Smashline reads a row whose first callback is null as no row at all, and stops the game
unsafe extern "C" fn no_callback(_: *mut u64, _: *mut BattleObjectModuleAccessor) -> i32 {
    0
}

// gives a fighter's article table a row, of 0 copies, for an article its own articles make: Smashline only clones an
// article it finds in the fighter's table, and stops the game otherwise
unsafe fn add_made_article(article: i32) {
    let table = if article == *WEAPON_KIND_MARIO_PUMP_WATER {
        0x4fe4620
    } else if article == *WEAPON_KIND_PIKACHU_KAMINARI {
        0x5013b28
    } else if article == *WEAPON_KIND_PICHU_KAMINARI {
        0x500da50
    } else if article == *WEAPON_KIND_ROSETTA_STARPIECE {
        0x5030768
    } else if article == *WEAPON_KIND_DUCKHUNT_GUNMANBULLET {
        0x4faba30
    } else if article == *WEAPON_KIND_PACMAN_FIREHYDRANT_WATER {
        0x5002510
    } else {
        return;
    };
    // the rows' address, then their count
    let table = (getRegionAddress(Region::Text) as usize + table) as *mut usize;
    let mut rows = std::slice::from_raw_parts(*table as *const ArticleRow, *table.add(1)).to_vec();
    if rows.iter().any(|row| row.kind == article) {
        return;
    }
    rows.push(ArticleRow { kind: article, count: 0, callbacks: [no_callback as usize; 2], flags: 0 });
    let rows = rows.leak();
    *table = rows.as_ptr() as usize;
    *table.add(1) = rows.len();
}

// adds an article's clones, by custom number, from its install, and gives their numbers and weapon kinds
pub fn register(owner: i32, fighter: &str, article: i32, special: Special, clones: &[(u8, &str)]) -> Vec<(u8, i32)> {
    let mut kinds = Vec::new();
    unsafe { add_made_article(article); }
    for (number, name) in clones {
        let kind = match dionysus_api::clone_article(fighter, article, fighter, name) {
            Ok(kind) => kind,
            Err(error) => {
                crate::log(&format!("[Divergence] article clone {}_{} refused: {:?}", fighter, name, error));
                continue;
            }
        };
        // the clone's own row in the fighter's article table would load more copies of it
        if let Some(index) = dionysus_api::article_index(owner, kind) {
            smashline::update_weapon_count(owner, index, 0);
        }
        crate::log(&format!("[Divergence] article clone {}_{} is weapon kind {:#x}", fighter, name, kind));
        unsafe {
            CLONES.push(ArticleClone { owner, article, special, number: *number, kind });
        }
        kinds.push((*number, kind));
    }
    kinds
}

// makes a clone with a row of its own, for one custom number, and gives its weapon kind and its generate id (-1 if refused)
pub fn register_own(owner: i32, fighter: &str, article: i32, special: Special, number: u8, name: &str) -> (i32, i32) {
    let kind = match dionysus_api::clone_article(fighter, article, fighter, name) {
        Ok(kind) => kind,
        Err(error) => {
            crate::log(&format!("[Divergence] article clone {}_{} refused: {:?}", fighter, name, error));
            return (-1, -1);
        }
    };
    let index = dionysus_api::article_index(owner, kind).unwrap_or(-1);
    crate::log(&format!("[Divergence] article clone {}_{} is weapon kind {:#x}, generate id {}", fighter, name, kind, index));
    if index >= 0 {
        unsafe {
            OWN_ARTICLES.push(OwnArticle { clone: ArticleClone { owner, article, special, number, kind }, index: index as usize });
        }
    }
    (kind, index)
}

// the costume slot of a fighter entry, which is known before the fighter is made
unsafe fn slot_of(entry: i32) -> Option<usize> {
    let manager = fighter_manager();
    if manager.is_null() || !(0..8).contains(&entry) {
        return None;
    }
    // the manager's entries start at + 0x20
    if *((*(manager as *const usize) + 0x20 + entry as usize * 8) as *const usize) == 0 {
        return None;
    }
    let info = lua_bind::FighterManager::get_fighter_information(manager, smash::app::FighterEntryID(entry));
    Some(lua_bind::FighterInformation::fighter_color(info) as usize)
}

// a fighter's articles are about to be set up: x1 is its article table, w4 its entry. the rows of the clones its slot uses
// are filled as one copy of the article they're made from, and swap_kind makes them the clone
#[skyline::hook(offset = 0x3a6270, inline)]
unsafe fn article_table(ctx: &mut skyline::hooks::InlineCtx) {
    let table = ctx.registers[1].x() as *const usize;
    if table.is_null() || OWN_ARTICLES.is_empty() {
        return;
    }
    let rows = std::slice::from_raw_parts(*table as *const ArticleRow, *table.add(1));
    let has_row = |own: &OwnArticle| own.index < rows.len() && rows.iter().any(|row| row.kind == own.clone.article && row.count > 0);
    if !OWN_ARTICLES.iter().any(|own| has_row(own)) {
        return;
    }
    let Some(slot) = slot_of(ctx.registers[4].w() as i32) else { return };
    let used: Vec<&OwnArticle> = OWN_ARTICLES.iter()
        .filter(|own| has_row(own) && config::slot_number(own.clone.owner, slot, own.clone.special) == own.clone.number)
        .collect();
    if used.is_empty() {
        return;
    }
    let kinds: Vec<i32> = used.iter().map(|own| own.clone.kind).collect();
    let filled = FILLED.iter().find(|(from, with, _)| *from == table as usize && *with == kinds).map(|(_, _, filled)| *filled);
    let filled = filled.unwrap_or_else(|| {
        let mut rows = rows.to_vec();
        for own in &used {
            let source = *rows.iter().find(|row| row.kind == own.clone.article && row.count > 0).unwrap();
            rows[own.index] = ArticleRow { count: 1, ..source };
        }
        let rows = rows.leak();
        let filled = Box::leak(Box::new([rows.as_ptr() as usize, rows.len()])).as_ptr() as usize;
        FILLED.push((table as usize, kinds.clone(), filled));
        crate::log(&format!("[Divergence] article table of slot {}: rows filled for weapon kinds {:?}", slot, kinds));
        filled
    });
    ctx.registers[1].set_x(filled as u64);
}

// an article about to be made: w1 is its kind, x28 its row, x22 its maker's articles, with the fighter's entry at + 0x230
unsafe fn swap_kind(ctx: &mut skyline::hooks::InlineCtx) {
    let article = ctx.registers[1].w() as i32;
    let row = ctx.registers[28].x() as usize;
    if let Some(own) = OWN_ARTICLES.iter().find(|own| own.clone.article == article && own.index == row) {
        ctx.registers[1].set_w(own.clone.kind as u32);
        return;
    }
    if !CLONES.iter().any(|clone| clone.article == article) {
        return;
    }
    let Some(slot) = slot_of(*((ctx.registers[22].x() + 0x230) as *const i32)) else { return };
    if let Some(clone) = CLONES.iter().find(|clone| clone.article == article && config::slot_number(clone.owner, slot, clone.special) == clone.number) {
        ctx.registers[1].set_w(clone.kind as u32);
    }
}

// the two places a fighter's articles are made
#[skyline::hook(offset = 0x3a651c, inline)]
unsafe fn article_made(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

#[skyline::hook(offset = 0x3a65c8, inline)]
unsafe fn article_made_early(ctx: &mut skyline::hooks::InlineCtx) {
    swap_kind(ctx);
}

// claude code: item customs. some fighters' items (Wii Fit Trainer's ball, Toon Link's bombs) are Dionysus clones of the
// vanilla item for their customs. the game spawns them its own way: only the kind it asks for is swapped, so a clone
// is still the same item with a name of its own. the clone tells which custom an item is, whoever holds it later.
// these items read their numbers from a vl.prc list that always answers with row 0. while such an item's own code
// runs, the list is pointed at its custom's row, so its numbers come from the usual vl.prcxml rows. without Dionysus
// there are no clones, and an item goes by the custom its owner plays. each fighter registers its item in its hooks.rs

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
pub fn register_item(item: ItemRows) {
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
unsafe fn swap_item_kind(ctx: &mut skyline::hooks::InlineCtx) {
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
    swap_item_kind(ctx);
}

#[skyline::hook(offset = 0x3a6ecc, inline)]
unsafe fn article_item_spawn_have(ctx: &mut skyline::hooks::InlineCtx) {
    swap_item_kind(ctx);
}

// Pac-Man making the fruit he holds
#[skyline::hook(offset = 0xe2b218, inline)]
unsafe fn pacman_fruit_spawn(ctx: &mut skyline::hooks::InlineCtx) {
    swap_item_kind(ctx);
}

// an item made by a fighter's status (R.O.B. firing his gyro)
#[skyline::hook(offset = 0x2284384, inline)]
unsafe fn status_item_spawn(ctx: &mut skyline::hooks::InlineCtx) {
    swap_item_kind(ctx);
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

// lets a registered item change the attack it is about to make, false if it makes none (hits.rs)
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

// claude code: a reflector that gives the projectiles it sends back a hit of its own (Joker's and K. Rool's Paralyzing
// counters). the game reflects a projectile by multiplying its own damage: here the hitboxes it has out are written
// over as it changes sides, and the ones it makes later (its scripts can start over) as they are set (hits.rs)

// one custom's hit. the projectile keeps its size, hitlag, sound level and effects
pub struct ReflectedHit {
    pub owner: i32,
    pub special: Special,
    pub number: u8,
    // the statuses the reflector is out in, so other ways to reflect (a Franklin Badge) stay as they are
    pub statuses: Vec<i32>,
    pub power: f32,
    pub angle: i32,
    pub kbg: i32,
    pub fkb: i32,
    pub bkb: i32,
    pub attr: u64,
    pub sound_attr: smash_rs::app::CollisionSoundAttr
}

static mut HITS: Vec<ReflectedHit> = Vec::new();

// the projectiles sent back with such a hit: their id, the reflecting fighter's id, the hit's place in HITS
static mut REFLECTED: Vec<(u32, u32, usize)> = Vec::new();

// adds a custom's hit, from its fighter's install
pub fn register_reflect(hit: ReflectedHit) {
    unsafe { HITS.push(hit) }
}

// writes the reflector's hit over a hitbox of a projectile it sent back. any other hitbox goes by untouched
pub unsafe fn rewrite(boma: &mut BattleObjectModuleAccessor, data: &mut smash_rs::app::AttackData) {
    let Some((_, owner, hit)) = REFLECTED.iter().find(|reflected| reflected.0 == boma.battle_object_id) else { return };
    // ids are used again: a new projectile under this one hasn't been reflected, or by someone else
    if ReflectModule::object_id(boma) as u32 != *owner {
        return;
    }
    let hit = &HITS[*hit];
    data.power = hit.power;
    data.vector = hit.angle;
    data.r_eff = hit.kbg;
    data.r_fix = hit.fkb;
    data.r_add = hit.bkb;
    data.no_scale = false;
    data.attr = smash_rs::phx::Hash40(hit.attr);
    data.sound_attr = hit.sound_attr;
}

// a projectile changes sides: inside the game's weapon attack callback (0x33a85c0), only on a reflect and right before
// the weapon takes its new team from ReflectModule (weapon vtable 28). x19 is the weapon
#[skyline::hook(offset = 0x33a865c, inline)]
unsafe fn weapon_reflected(ctx: &mut skyline::hooks::InlineCtx) {
    let boma = &mut *(*((ctx.registers[19].x() + 0x20) as *const *mut BattleObjectModuleAccessor));
    let id = boma.battle_object_id;
    REFLECTED.retain(|reflected| reflected.0 != id && sv_battle_object::is_active(reflected.0));
    let owner_id = ReflectModule::object_id(boma) as u32;
    if !sv_battle_object::is_active(owner_id) {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    if !owner.is_fighter() {
        return;
    }
    let status = StatusModule::status_kind(owner);
    let Some(hit) = HITS.iter().position(|hit| hit.owner == owner.kind()
        && hit.statuses.contains(&status)
        && config::custom_number(owner, hit.special) == hit.number) else { return };
    REFLECTED.push((id, owner_id, hit));
    // the damage is the counter's as it is: no reflect multiplier, no charge
    ReflectModule::set_attack_mul(boma, 1.0);
    AttackModule::set_power_mul(boma, 1.0);
    for id in 0..8 {
        if AttackModule::is_attack(boma, id, false) {
            let data = AttackModule::attack_data(boma, id, false) as *mut smash_rs::app::AttackData;
            rewrite(boma, &mut *data);
            crate::fighters::common::general_statuses::damage::mark_inescapable(boma, id, false);
        }
    }
}

// effect files: frees the extra ones smashline loads

const SLOTS: usize = 0x18000;
const SLOT_SIZE: usize = 0xa8;
const SLOT_COUNT: usize = 30;
const SLOT_USERS: usize = 0x98;
const SLOT_UNLOAD: usize = 0xa0;
const FIGHTER_HANDLES: std::ops::Range<i32> = 0x300..0x400;
const TRANSPLANT_HANDLE: i32 = 2000;

// claude code: the game has room for 30 effect files. smashline loads a fighter's transplant file beside
// its own (same handle + 2000), but nothing ever let go of it: each fighter with one kept a slot until
// the game closed, and once all 30 were taken the next fighter's own effects didn't load. this point is
// where a file's last user leaves (13.0.5), with the table already locked: a fighter's takes its
// transplant along, the way the game marks any other file for unloading
#[skyline::hook(offset = 0x3563df8, inline)]
unsafe fn unload_transplant(ctx: &mut skyline::hooks::InlineCtx) {
    let slots = ctx.registers[20].x() as usize + SLOTS;
    let handle = *((slots + ctx.registers[8].x() as usize * SLOT_SIZE) as *const i32);
    if !FIGHTER_HANDLES.contains(&handle) {
        return;
    }
    for index in 0..SLOT_COUNT {
        let slot = slots + index * SLOT_SIZE;
        let users = (slot + SLOT_USERS) as *mut i32;
        if *(slot as *const i32) == handle + TRANSPLANT_HANDLE && *users > 0 {
            *users = 0;
            *((slot + SLOT_UNLOAD) as *mut u8) = 1;
            crate::log(&format!("[Divergence] effects: transplant of {:#x} unloaded (slot {})", handle, index));
        }
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        article_table,
        article_made,
        article_made_early
    );
    skyline::install_hooks!(
        article_item_spawn,
        article_item_spawn_have,
        status_item_spawn,
        pacman_fruit_spawn,
        item_status_exec,
        item_status_end,
        item_status_start
    );
    skyline::install_hooks!(weapon_reflected);
    skyline::install_hooks!(unload_transplant);
}
