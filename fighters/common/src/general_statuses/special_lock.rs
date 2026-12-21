// claude code: no special fall. a move that would end in special fall just falls, and its special is locked until landing or
// getting hit. status requests go through function_hooks/lua_bind_hook.rs
use super::*;

// claude code: universal no special fall (made from HDR's per-move edits, which swap a move's
// FALL_SPECIAL for FALL and lock it until landing or getting hit). the "used this airtime" flag for a
// generic special status, if it is one
pub unsafe fn special_used_flag(status_kind: i32) -> Option<i32> {
    if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N { Some(vars::common::instance::SPECIAL_N_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S { Some(vars::common::instance::SPECIAL_S_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI { Some(vars::common::instance::SPECIAL_HI_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW { Some(vars::common::instance::SPECIAL_LW_USED) }
    else { None }
}

// claude code: all four "used this airtime" flags
pub unsafe fn special_used_flags() -> [i32; 4] {
    [
        vars::common::instance::SPECIAL_N_USED,
        vars::common::instance::SPECIAL_S_USED,
        vars::common::instance::SPECIAL_HI_USED,
        vars::common::instance::SPECIAL_LW_USED,
    ]
}

// claude code: locks the special this fall came from (LAST_SPECIAL_KIND), or all four if it's unknown
pub unsafe fn lock_last_special(boma: &mut BattleObjectModuleAccessor) {
    let last = VarModule::get_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND);
    match special_used_flag(last) {
        Some(flag) => VarModule::on_flag(boma.object(), flag),
        None => for flag in special_used_flags() { VarModule::on_flag(boma.object(), flag); }
    }
}

// claude code: per-frame side of the universal no special fall (function_hooks/lua_bind_hook.rs).
// Backs up the hooks (remembers specials, turns any leftover FALL_SPECIAL into FALL) and gives
// specials back on landing, getting hit or dying
pub unsafe extern "C" fn no_special_fall(fighter: &mut L2CFighterCommon) {
    let status_kind = fighter.status();

    if special_used_flag(status_kind).is_some() {
        VarModule::set_int(fighter.battle_object, vars::common::instance::LAST_SPECIAL_KIND, status_kind);
    }

    if status_kind != *FIGHTER_STATUS_KIND_FALL_SPECIAL {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::FOOTSTOOLED);
    }
    // a footstool's special fall is the one that stays (general_statuses/footstool.rs)
    else if !general_statuses::footstool::is_footstool_fall(fighter.boma()) {
        lock_last_special(fighter.boma());
        fighter.change_status_req(*FIGHTER_STATUS_KIND_FALL, false);
        return;
    }

    let is_hit_or_dead = fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL,
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH
    ]);
    let is_landed = !fighter.is_situation(*SITUATION_KIND_AIR);
    if is_landed || is_hit_or_dead {
        for flag in special_used_flags() {
            VarModule::off_flag(fighter.battle_object, flag);
        }
        general_statuses::walljump::clear_air_specials(fighter.battle_object);
    }
    if is_hit_or_dead
    || (fighter.is_situation(*SITUATION_KIND_GROUND) && status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N) {
        VarModule::set_int(fighter.battle_object, vars::common::instance::LAST_SPECIAL_KIND, 0);
    }
}

// claude code: true when `term` would start a special that is locked this airtime. the per-frame
// `no_special_fall` gives specials back on landing, getting hit or dying
pub unsafe fn is_special_term_locked(boma: &mut BattleObjectModuleAccessor, term: i32) -> bool {
    let flag = if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N_COMMAND, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N2_COMMAND].contains(&term) {
        vars::common::instance::SPECIAL_N_USED
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S_COMMAND].contains(&term) {
        vars::common::instance::SPECIAL_S_USED
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI_COMMAND].contains(&term) {
        vars::common::instance::SPECIAL_HI_USED
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW_COMMAND].contains(&term) {
        vars::common::instance::SPECIAL_LW_USED
    } else {
        return false;
    };
    VarModule::is_flag(boma.object(), flag)
}
