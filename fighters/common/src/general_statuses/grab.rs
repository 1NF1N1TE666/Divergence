// claude code: grabs without mashing or pummels. a grab holds for 60 frames (common `capture_cut_frame`). the attacker can
// throw at any time in it, and its end is a throw instead of a release. the attacker always gets the throw they input, or the one
// toward the nearest blast zone without one. an opponent holding that direction as the throw starts can't be grabbed again until
// their hitstun ends: the damage statuses start the immunity, and the game counts it down
use super::*;

// a throw's direction from the attacker's side, kept in GRAB_THROW_* (0 = none picked)
const THROW_F: i32 = 1;
const THROW_B: i32 = 2;
const THROW_HI: i32 = 3;
const THROW_LW: i32 = 4;

// frames from the throw's start the opponent can still guess it. the ones before it are the game's own input buffer (`precede`)
const GUESS_FRAMES: i32 = 3;

// how far the opponent's stick has to be tilted for a guess
const GUESS_STICK: f32 = 0.5;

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

// the opponent's guess, as the attacker's throw. a held stick first, as the game's throw commands only come from a fresh tilt.
// then the command still in the buffer, by the opponent's own facing, so forward and back swap when they face the attacker
unsafe fn guess_input(opponent: &mut BattleObjectModuleAccessor, attacker_lr: f32) -> i32 {
    // the direction a fighter tilts either stick in, as the attacker's throw
    let left = (opponent.left_stick_x(), opponent.left_stick_y());
    let right = (opponent.right_stick_x(), opponent.right_stick_y());
    let (x, y) = if left.0.abs().max(left.1.abs()) >= GUESS_STICK { left } else { right };
    let x = x * attacker_lr;
    let held = if x.abs().max(y.abs()) < GUESS_STICK {
        0
    } else if y.abs() > x.abs() {
        if y > 0.0 { THROW_HI } else { THROW_LW }
    } else if x > 0.0 {
        THROW_F
    } else {
        THROW_B
    };
    if held != 0 {
        return held;
    }
    let is_facing = opponent.lr() != attacker_lr;
    match throw_input(opponent) {
        THROW_F if is_facing => THROW_B,
        THROW_B if is_facing => THROW_F,
        input => input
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

// starts the grab immunity for this much hitstun, on a fighter who guessed the throw (GRAB_GUESSED) or whose immunity still runs
// (a combo). it's the game's own regrab immunity: the game counts it down outside hitlag, whatever the status, and lets grabs
// connect again at 0. common `invalid_capture_frame` leaves 1 frame of it after any grab, so that much isn't one of these
pub unsafe fn start_grab_immunity(boma: &mut BattleObjectModuleAccessor, hitstun: i32) {
    let left = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_INVALID_CAPTURE_FRAME);
    if hitstun <= 0 || (left <= 1 && !VarModule::is_flag(boma.object(), vars::common::instance::GRAB_GUESSED)) {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::GRAB_GUESSED);
    boma.set_int(hitstun.max(left), *FIGHTER_INSTANCE_WORK_ID_INT_INVALID_CAPTURE_FRAME);
    boma.off_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_CHECK_CATCH);
    HitModule::set_check_catch(boma, false, 0);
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

// the four throws' statuses, each fighter's own (forward, back, up, down)
unsafe fn throw_statuses(boma: &mut BattleObjectModuleAccessor) -> [i32; 4] {
    [THROW_F_STATUS_KIND, THROW_B_STATUS_KIND, THROW_HI_STATUS_KIND, THROW_LW_STATUS_KIND]
        .map(|global| get_fighter_common_from_accessor(boma).global_table[global].get_i32())
}

// marks the opponent if they're guessing the throw they're in. HDR's buffered wavedash: checked as the status is requested, for
// inputs already in the buffer, then on each of its first frames, and once marked it stays. their damage status reads the mark
unsafe fn check_guess(boma: &mut BattleObjectModuleAccessor) {
    let Some(opponent) = held_opponent(boma) else { return };
    let throw = VarModule::get_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER);
    let guess = guess_input(&mut *opponent, boma.lr());
    if throw != 0 && guess == throw {
        VarModule::on_flag((*opponent).object(), vars::common::instance::GRAB_GUESSED);
    }
}

// runs every frame on the attacker: notes their input through the hold, throws when its time is up, and
// checks the opponent's guess as the throw starts
pub unsafe extern "C" fn grab_hold(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN]) {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, 0);
        return;
    }
    // a throw's first frames, while the opponent can still guess it
    let status = boma.status();
    if boma.status_frame() < GUESS_FRAMES && (status == *FIGHTER_STATUS_KIND_THROW || throw_statuses(boma).contains(&status)) {
        check_guess(boma);
        return;
    }
    if !is_holding(boma) {
        return;
    }
    // keeps the last throw the attacker input
    let input = throw_input(boma);
    if input != 0 {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, input);
    }
    let Some(opponent) = held_opponent(boma) else { return };
    // the grab's time is up (common `capture_cut_frame`, counted down on the held fighter)
    if boma.is_situation(*SITUATION_KIND_GROUND)
    && (*opponent).status() == *FIGHTER_STATUS_KIND_CAPTURE_WAIT
    && ControlModule::get_clatter_time(opponent, 0) <= 0.0 {
        // which throw is up to throw_request
        StatusModule::change_status_request_from_script(boma, *FIGHTER_STATUS_KIND_THROW, true);
    }
}

// the held fighter's own release at the end of the grab: refused, as the attacker throws them that same moment. a grab
// broken any other way (the attacker hit, or off the ground) still lets go
pub unsafe fn is_release_refused(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    // the grab's time is up (common `capture_cut_frame`, counted down on the held fighter)
    if ![*FIGHTER_STATUS_KIND_CAPTURE_CUT, *FIGHTER_STATUS_KIND_CAPTURE_JUMP].contains(&status_kind)
    || !(boma.status() == *FIGHTER_STATUS_KIND_CAPTURE_WAIT && ControlModule::get_clatter_time(boma, 0) <= 0.0) {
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
    let throws = throw_statuses(boma);
    if status_kind != *FIGHTER_STATUS_KIND_THROW && !throws.contains(&status_kind) {
        return status_kind;
    }
    // keeps the last throw the attacker input
    let input = throw_input(boma);
    if input != 0 {
        VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, input);
    }
    // the throw that comes out: the attacker's input, or the nearest blast zone's without one
    let picked = match VarModule::get_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER) {
        0 => {
            // the throw toward the blast zone the opponent is nearest to. each distance counts as a share of the way from the middle
            // of the blast zones to their edge: in plain units the floor is nearly always closest to the bottom one, even at a ledge
            let pos = *PostureModule::pos(held_opponent(boma).unwrap_or(boma));
            let zone = sv_camera_manager::dead_range(get_fighter_common_from_accessor(boma).lua_state_agent);
            let (left, right, top, bottom) = (zone.x, zone.y, zone.z, zone.w);
            let x = (pos.x * 2.0 - left - right) / (right - left);
            let y = (pos.y * 2.0 - top - bottom) / (top - bottom);
            if y.abs() > x.abs() {
                if y > 0.0 { THROW_HI } else { THROW_LW }
            } else if x * boma.lr() >= 0.0 {
                THROW_F
            } else {
                THROW_B
            }
        }
        input => input
    };
    // kept for the throw's first frames (grab_hold)
    VarModule::set_int(boma.object(), vars::common::instance::GRAB_THROW_ATTACKER, picked);
    check_guess(boma);
    let (throw, term) = match picked {
        THROW_F => (throws[0], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_F),
        THROW_B => (throws[1], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_B),
        THROW_HI => (throws[2], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_HI),
        _ => (throws[3], *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_THROW_LW)
    };
    boma.set_int(term, *FIGHTER_STATUS_CATCH_WAIT_WORK_INT_LAST_STRANS);
    throw
}
