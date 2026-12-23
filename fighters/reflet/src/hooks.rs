// Robin's perma_ and no_ edits: which tomes and Levin Sword never run out or never have a use, and the hook that keeps the empty
// ones from coming back
use super::*;

// how many uses an item is held at for good
#[derive(Clone, Copy, PartialEq)]
pub enum Uses {
    Full,
    Empty
}

// what a tome or the Levin Sword (its MAGIC_KIND) is held at, None when it's used up and comes back as usual. any perma_ edit
// that covers it wins over any no_ edit
pub unsafe fn fixed_uses(boma: *mut BattleObjectModuleAccessor, magic: i32) -> Option<Uses> {
    let is_sword = magic == *FIGHTER_REFLET_MAGIC_KIND_SWORD;
    let (perma, no) = if is_sword {
        ("perma_levin", "no_levin")
    } else if magic == *FIGHTER_REFLET_MAGIC_KIND_THUNDER {
        ("perma_thunder", "no_thunder")
    } else if magic == *FIGHTER_REFLET_MAGIC_KIND_GIGA_FIRE {
        ("perma_arcfire", "no_arcfire")
    } else if magic == *FIGHTER_REFLET_MAGIC_KIND_EL_WIND {
        ("perma_elwind", "no_elwind")
    } else if magic == *FIGHTER_REFLET_MAGIC_KIND_RIZAIA {
        ("perma_nosferatu", "no_nosferatu")
    } else {
        return None;
    };
    let has = |edit: &str, tomes: &str, all: &str| {
        config::has_edit(boma, edit) || config::has_edit(boma, all) || (!is_sword && config::has_edit(boma, tomes))
    };
    if has(perma, "perma_tomes", "perma_all") {
        Some(Uses::Full)
    } else if has(no, "no_tomes", "no_all") {
        Some(Uses::Empty)
    } else {
        None
    }
}

// one item's way back, every frame: with no uses left it counts `revival_count` down, then refills it, and shows and sounds it
// (main 0x100b900). an empty one's count stays at the top, so it's never back and the HUD shows no progress
#[skyline::hook(offset = 0x100b900)]
unsafe fn reflet_revive_item(boma: *mut BattleObjectModuleAccessor, points: i32, max: u64, revival_count: i32, revival_frame: u64, magic: i32, is_float: bool) {
    if fixed_uses(boma, magic) == Some(Uses::Empty) {
        let frame = WorkModule::get_param_int(boma, hash40("param_private"), revival_frame);
        WorkModule::set_int(boma, frame, revival_count);
        return;
    }
    original!()(boma, points, max, revival_count, revival_frame, magic, is_float)
}

pub fn install() {
    skyline::install_hooks!(reflet_revive_item);
}
