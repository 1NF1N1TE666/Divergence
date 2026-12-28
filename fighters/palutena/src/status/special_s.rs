use super::*;
use globals::*;
use config::{Param, Special};

// claude code: Reflect Barrier (Sm4sh's side special, custom 1 on slots with customs in [bases];
// slots without one keep Ultimate's Explosive Flame). Ultimate folded the move into Counter: Counter's
// reflect status plays Sm4sh's Reflect Barrier anim (special_lw_reflect, 70 frames in both games) and puts
// out the same reflection board article. So side special plays that status whole (config::copy_status),
// and its scripts (acmd/specials.rs) and the board's (reflectionboard/) switch to Sm4sh's while the
// fighter is in SPECIAL_S. Counter doesn't reflect on those slots, only counters (acmd/specials.rs)
pub unsafe fn reflect_barrier(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Side, *FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_REFLECT, *FIGHTER_STATUS_KIND_SPECIAL_S);
}

// true while this fighter (or the board's owner) is in Reflect Barrier
pub unsafe fn in_barrier(boma: *mut BattleObjectModuleAccessor) -> bool {
    let Some(owner) = config::fighter_of(boma) else { return false };
    StatusModule::status_kind(owner) == *FIGHTER_STATUS_KIND_SPECIAL_S && config::has_customs(owner)
}

// Reflect Barrier's board, from its game script. it reads its params while it's made, before its id is known,
// so REFLECT_BARRIER_MAKING covers that moment
pub unsafe fn make_board(boma: *mut BattleObjectModuleAccessor) {
    let object = (*boma).object();
    VarModule::on_flag(object, vars::palutena::instance::REFLECT_BARRIER_MAKING);
    ArticleModule::generate_article(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD, false, -1);
    VarModule::off_flag(object, vars::palutena::instance::REFLECT_BARRIER_MAKING);
    VarModule::set_int(object, vars::palutena::instance::REFLECT_BARRIER_BOARD, 0);
    if ArticleModule::is_exist(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD) {
        let article = ArticleModule::get_article(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD);
        VarModule::set_int(object, vars::palutena::instance::REFLECT_BARRIER_BOARD, lua_bind::Article::get_battle_object_id(article) as i32);
    }
}

// Counter's reflect makes a board of its own: Reflect Barrier's is forgotten
pub unsafe fn forget_board(boma: *mut BattleObjectModuleAccessor) {
    VarModule::set_int((*boma).object(), vars::palutena::instance::REFLECT_BARRIER_BOARD, 0);
}

// true for the board Reflect Barrier put out (or is putting out)
pub unsafe fn is_barrier_board(board: *mut BattleObjectModuleAccessor) -> bool {
    if utility::get_kind(&mut *board) != *WEAPON_KIND_PALUTENA_REFLECTIONBOARD {
        return false;
    }
    let Some(owner) = config::fighter_of(board) else { return false };
    let object = (*owner).object();
    if VarModule::is_flag(object, vars::palutena::instance::REFLECT_BARRIER_MAKING) {
        return true;
    }
    let id = VarModule::get_int(object, vars::palutena::instance::REFLECT_BARRIER_BOARD) as u32;
    id != 0 && sv_battle_object::is_active(id) && sv_battle_object::module_accessor(id) == board
}

const PARAM_REFLECTIONBOARD: u64 = hash40("param_reflectionboard");
const PARAM_REFLECTOR: u64 = hash40("param_reflector");
const LIFE: u64 = hash40("life");
const MOVE_FRAME: u64 = hash40("move_frame");
const MOVE_SPEED: u64 = hash40("move_speed");
const ATTACK_MUL: u64 = hash40("attack_mul");

// Sm4sh's board (vl group 22 and 23 on 1NF1N1TE's sheet; Ultimate's rows hold the same fields): it lives 60
// frames (Ultimate's Counter board 45), slides forward at 0.4 for its first 36 frames (Ultimate's stays put),
// and reflects at x1.17 (Ultimate 1.4). Durability 50 and the rest match
unsafe fn barrier_params(boma: *mut BattleObjectModuleAccessor, _owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    let value = match (param_type, param_hash) {
        (PARAM_REFLECTIONBOARD, LIFE) => Param::Float(60.0),
        (PARAM_REFLECTIONBOARD, MOVE_FRAME) => Param::Int(36),
        (PARAM_REFLECTIONBOARD, MOVE_SPEED) => Param::Float(0.4),
        (PARAM_REFLECTOR, ATTACK_MUL) => Param::Float(1.17),
        _ => return None
    };
    if utility::get_category(&mut *boma) == *BATTLE_OBJECT_CATEGORY_WEAPON && is_barrier_board(boma) {
        Some(value)
    } else {
        None
    }
}

// one override per fighter kind: the barrier board's params, then Lightweight's stats
unsafe fn palutena_params(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    barrier_params(boma, owner, param_type, param_hash).or_else(|| super::lightweight::params(boma, owner, param_type, param_hash))
}

// installs this file's hooks
pub fn install() {
    config::register_param_override(*FIGHTER_KIND_PALUTENA, palutena_params);
}
