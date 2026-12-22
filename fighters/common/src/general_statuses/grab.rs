// claude code: grabs without mashing or pummels. a grab holds for 60 frames (common `capture_cut_frame`). the attacker can
// throw at any time in it, and its end is a throw instead of a release. either way both fighters' inputs pick the throw
use super::*;

// a throw's direction from the attacker's side, kept in GRAB_THROW_* (0 = none picked)
const THROW_F: i32 = 1;
const THROW_B: i32 = 2;
const THROW_HI: i32 = 3;
const THROW_LW: i32 = 4;

// the throw this fighter is inputting, by their own facing. the game's own throw commands, so its stick thresholds and buffer hold
unsafe fn throw_input(boma: *mut BattleObjectModuleAccessor) -> i32 {
    let commands = ControlModule::get_command_flag_cat(boma, 1);
    if commands & *FIGHTER_PAD_CMD_CAT2_FLAG_THROW_F != 0 {
        THROW_F
    } else if commands & *FIGHTER_PAD_CMD_CAT2_FLAG_THROW_B != 0 {
        THROW_B
    } else if commands & *FIGHTER_PAD_CMD_CAT2_FLAG_THROW_HI != 0 {
        THROW_HI
    } else if commands & *FIGHTER_PAD_CMD_CAT2_FLAG_THROW_LW != 0 {
        THROW_LW
    } else {
        0
    }
}

// the throw on the other end of the same axis
fn opposite(throw: i32) -> i32 {
    match throw {
        THROW_F => THROW_B,
        THROW_B => THROW_F,
        THROW_HI => THROW_LW,
        THROW_LW => THROW_HI,
        _ => 0
    }
}

// the fighter this one holds, if any
unsafe fn held_opponent(boma: *mut BattleObjectModuleAccessor) -> Option<*mut BattleObjectModuleAccessor> {
    let id = LinkModule::get_node_object_id(boma, *LINK_NO_CAPTURE) as u32;
    if id == *BATTLE_OBJECT_ID_INVALID as u32 || !sv_battle_object::is_active(id) {
        return None;
    }
    let opponent = sv_battle_object::module_accessor(id);
    if (*opponent).is_fighter() { Some(opponent) } else { None }
}

// keeps the last throw each of the two input. the opponent's forward and back are turned to the attacker's facing
unsafe fn note_throw_inputs(boma: &mut BattleObjectModuleAccessor) {
    let input = throw_input(boma);
    if input != 0 {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, input);
    }
    let Some(opponent) = held_opponent(boma) else { return };
    let input = match throw_input(opponent) {
        side @ (THROW_F | THROW_B) if (*opponent).lr() != boma.lr() => opposite(side),
        other => other
    };
    if input != 0 {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_OPPONENT, input);
    }
}

// the throw that comes out: the opponent's when it's opposite the attacker's, or when only they picked one. random with
// no pick at all
unsafe fn pick_throw(boma: &mut BattleObjectModuleAccessor) -> i32 {
    let attacker = VarModule::get_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER);
    let opponent = VarModule::get_int(boma.object(), vars::common::instance::GRAB_THROW_OPPONENT);
    match (attacker, opponent) {
        (0, 0) => THROW_F + smash::app::sv_math::rand(hash40("fighter"), 4),
        (0, _) => opponent,
        _ if opponent == opposite(attacker) => opponent,
        _ => attacker
    }
}

// the attacker's statuses with a foe in hand and no throw out yet. CATCH_ATTACK is for CPUs, the only ones who still pummel
unsafe fn is_holding(boma: &mut BattleObjectModuleAccessor) -> bool {
    [
        *FIGHTER_STATUS_KIND_CATCH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_DASH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_WAIT,
        *FIGHTER_STATUS_KIND_CATCH_ATTACK
    ].contains(&boma.status())
}

// the grab's time is up (common `capture_cut_frame`, counted down on the held fighter)
unsafe fn is_grab_over(held: *mut BattleObjectModuleAccessor) -> bool {
    (*held).status() == *FIGHTER_STATUS_KIND_CAPTURE_WAIT && ControlModule::get_clatter_time(held, 0) <= 0.0
}

// runs every frame on the attacker: notes both fighters' inputs through the hold, and throws when its time is up
pub unsafe extern "C" fn grab_hold(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN]) {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, 0);
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_OPPONENT, 0);
        return;
    }
    if !is_holding(boma) {
        return;
    }
    note_throw_inputs(boma);
    let Some(opponent) = held_opponent(boma) else { return };
    if boma.is_situation(*SITUATION_KIND_GROUND) && is_grab_over(opponent) {
        // which throw is up to throw_request
        StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_THROW, true);
    }
}

// the held fighter's own release at the end of the grab: refused, as the attacker throws them that same moment. a grab
// broken any other way (the attacker hit, or off the ground) still lets go
pub unsafe fn is_release_refused(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    if ![*FIGHTER_STATUS_KIND_CAPTURE_CUT, *FIGHTER_STATUS_KIND_CAPTURE_JUMP].contains(&status_kind) || !is_grab_over(boma) {
        return false;
    }
    let id = LinkModule::get_parent_object_id(boma, *LINK_NO_CAPTURE) as u32;
    if id == *BATTLE_OBJECT_ID_INVALID as u32 || !sv_battle_object::is_active(id) {
        return false;
    }
    let holder = &mut *sv_battle_object::module_accessor(id);
    holder.is_fighter() && holder.is_situation(*SITUATION_KIND_GROUND) && is_holding(holder)
}

// any throw out of the hold, the attacker's own or the one at the end of its time, becomes the picked one, set up as
// vanilla's CatchCont does: each fighter's own status for that direction (global table 0x45 to 0x48, so cargo-style throws
// still work), and the direction itself for THROW to read
pub unsafe fn throw_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> i32 {
    if !is_holding(boma) {
        return status_kind;
    }
    let throws = [THROW_F_STATUS_KIND, THROW_B_STATUS_KIND, THROW_HI_STATUS_KIND, THROW_LW_STATUS_KIND]
        .map(|global| get_fighter_common_from_accessor(boma).global_table[global].get_i32());
    if status_kind != *FIGHTER_STATUS_KIND_THROW && !throws.contains(&status_kind) {
        return status_kind;
    }
    note_throw_inputs(boma);
    let (throw, term) = match pick_throw(boma) {
        THROW_F => (throws[0], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_F),
        THROW_B => (throws[1], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_B),
        THROW_HI => (throws[2], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_HI),
        _ => (throws[3], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_LW)
    };
    boma.set_int(term, *FIGHTER_STATUS_CATCH_WAIT_WORK_INT_LAST_STRANS);
    throw
}
