use super::*;
use globals::*;
use config::{Param, Special};

// claude code: Reflect Barrier (Sm4sh's side special, custom 1 on slots with a [customs.palutena] entry;
// slots without one keep Ultimate's Explosive Flame). Ultimate folded the move into Counter: Counter's
// reflect status plays Sm4sh's Reflect Barrier anim (special_lw_reflect, 70 frames in both games) and puts
// out the same reflection board article. So side special plays that status whole (config::copy_status),
// and its scripts (acmd/specials.rs) and the board's (reflectionboard/) switch to Sm4sh's while the
// fighter is in SPECIAL_S. Counter's own reflect is untouched
pub unsafe fn reflect_barrier(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Side, *FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_REFLECT, *FIGHTER_STATUS_KIND_SPECIAL_S);
}

// true while this fighter (or the board's owner) is in Reflect Barrier
pub unsafe fn in_barrier(boma: *mut BattleObjectModuleAccessor) -> bool {
    let owner = match config::fighter_of(boma) {
        Some(owner) => owner,
        None => return false
    };
    StatusModule::status_kind(owner) == *FIGHTER_STATUS_KIND_SPECIAL_S && config::has_customs(owner)
}

// the board Reflect Barrier put out, per entry: its object id (0 = none) and whether one is being made
// right now (the board reads its params while it's made, before its id is known)
static mut BOARDS: [u32; 8] = [0; 8];
static mut MAKING: [bool; 8] = [false; 8];

// this fighter's entry, 0 to 7
unsafe fn entry(fighter: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(fighter, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize
}

// Reflect Barrier's board, from its game script
pub unsafe fn make_board(boma: *mut BattleObjectModuleAccessor) {
    let e = entry(boma);
    MAKING[e] = true;
    ArticleModule::generate_article(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD, false, -1);
    MAKING[e] = false;
    BOARDS[e] = 0;
    if ArticleModule::is_exist(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD) {
        let article = ArticleModule::get_article(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD);
        BOARDS[e] = lua_bind::Article::get_battle_object_id(article) as u32;
    }
}

// Counter's reflect makes a board of its own: Reflect Barrier's is forgotten
pub unsafe fn forget_board(boma: *mut BattleObjectModuleAccessor) {
    BOARDS[entry(boma)] = 0;
}

// true for the board Reflect Barrier put out (or is putting out)
pub unsafe fn is_barrier_board(board: *mut BattleObjectModuleAccessor) -> bool {
    if utility::get_kind(&mut *board) != *WEAPON_KIND_PALUTENA_REFLECTIONBOARD {
        return false;
    }
    let owner = match config::fighter_of(board) {
        Some(owner) => owner,
        None => return false
    };
    let e = entry(owner);
    if MAKING[e] {
        return true;
    }
    let id = BOARDS[e];
    id != 0 && sv_battle_object::is_active(id) && sv_battle_object::module_accessor(id) == board
}

// Sm4sh's board (vl group 22 and 23 on 1NF1N1TE's sheet; Ultimate's rows hold the same fields): it lives 60
// frames (Ultimate's Counter board 45), slides forward at 0.4 for its first 36 frames (Ultimate's stays put),
// and reflects at x1.17 (Ultimate 1.4). Durability 50 and the rest match
unsafe fn barrier_params(boma: *mut BattleObjectModuleAccessor, _owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_WEAPON || !is_barrier_board(boma) {
        return None;
    }
    if param_type == hash40("param_reflectionboard") {
        if param_hash == hash40("life") {
            return Some(Param::Float(60.0));
        }
        if param_hash == hash40("move_frame") {
            return Some(Param::Int(36));
        }
        if param_hash == hash40("move_speed") {
            return Some(Param::Float(0.4));
        }
    }
    if param_type == hash40("param_reflector") && param_hash == hash40("attack_mul") {
        return Some(Param::Float(1.17));
    }
    None
}

// one override per fighter kind: the barrier board's params, then Lightweight's stats
unsafe fn palutena_params(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    barrier_params(boma, owner, param_type, param_hash).or_else(|| super::lightweight::params(boma, owner, param_type, param_hash))
}

// installs this file's hooks
pub fn install() {
    config::register_param_override(*FIGHTER_KIND_PALUTENA, palutena_params);
}
