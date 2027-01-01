// claude code: article customs. a custom's projectile is a Dionysus clone of the vanilla article, with a name and scripts
// of its own ("mario_fireball_fast"). the game makes a fighter's articles once, as the fighter loads, and keeps them for
// the match: only the kind it asks for is swapped there, by what config.toml gives the costume slot. the clone sits in
// the vanilla article's place, so the fighter's statuses and scripts find it under the usual generate id, and no fighter
// loads more articles than in vanilla. the model, params and native code stay the vanilla article's. an article made by
// another article (Luma's Star Bits) is swapped at the same place, as its maker loads. a clone can also have a row of its
// own, next to the vanilla article (Mega Man's Hyper Bomb is made from his buster shot, which he still needs). Dionysus
// empties such rows for a vanilla fighter, so the row is filled again for the costume slots that use it
use super::*;
use config::Special;
use skyline::hooks::{getRegionAddress, Region};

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

pub fn install() {
    skyline::install_hooks!(
        article_table,
        article_made,
        article_made_early
    );
}
