// Lua bind hooks: ground correction, edge slip-offs, status request filters and the
// situation kind, the module calls Divergence changes for every fighter
use super::*;

// true for the ground statuses that slip off edges instead of stopping
unsafe fn is_edge_slip_status(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && boma.is_situation(*SITUATION_KIND_GROUND) && boma.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_WAIT,
        *FIGHTER_STATUS_KIND_WALK,
        *FIGHTER_STATUS_KIND_DASH,
        *FIGHTER_STATUS_KIND_TURN_DASH,
        *FIGHTER_STATUS_KIND_SQUAT,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT,
        *FIGHTER_STATUS_KIND_SQUAT_F,
        *FIGHTER_STATUS_KIND_SQUAT_B,
        *FIGHTER_STATUS_KIND_SQUAT_RV,
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_AIR_LASSO_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL,
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_SONG,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_END,
        *FIGHTER_STATUS_KIND_LANDING_DAMAGE_LIGHT,
        *FIGHTER_STATUS_KIND_DOWN_DAMAGE,
        *FIGHTER_STATUS_KIND_SAVING_DAMAGE,
        *FIGHTER_STATUS_KIND_TREAD_DAMAGE,
        *FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV,
        *FIGHTER_STATUS_KIND_APPEAL
    ])
}

// claude code: slippery ground moves. the "stop at the edge" ground corrections become plain ground
// correction, so every grounded move can slide off edges. a command grab holding someone keeps its
// edge stop (is_command_grab_holding)
unsafe fn slide_off_correct_kind(boma: &mut BattleObjectModuleAccessor, kind: i32) -> i32 {
    if is_edge_stop_kind(kind) && !is_command_grab_holding(boma) {
        *GROUND_CORRECT_KIND_GROUND
    } else {
        kind
    }
}

// true for the ground correction kinds that stop at edges
unsafe fn is_edge_stop_kind(kind: i32) -> bool {
    kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP || kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK
}

// claude code: remembers, per status, that it asked to stop at edges (so it can slide off), and forgets
// it when the status switches to air correction itself (a move that really takes off). see
// slide_off_own_status (below), which gives such a status air physics once it's off the edge
unsafe fn note_edge_stop(boma: &mut BattleObjectModuleAccessor, kind: i32) {
    if !boma.is_fighter() || !VarModule::has_var_module(boma.object()) {
        return;
    }
    if is_edge_stop_kind(kind) {
        VarModule::on_flag(boma.object(), vars::common::status::EDGE_STOP_SLIPPED);
    } else if kind == *GROUND_CORRECT_KIND_AIR
    && !VarModule::is_flag(boma.object(), vars::common::status::SLID_OFF_OWN_STATUS) {
        VarModule::off_flag(boma.object(), vars::common::status::EDGE_STOP_SLIPPED);
    }
}

// claude code: the grab statuses that hold an opponent (pulling them in, holding, CPU pummels). these
// keep hold off an edge and play out like a throw. grabs themselves slide off but just fall
pub fn is_hold_kind(status_kind: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_CATCH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_DASH_PULL,
        *FIGHTER_STATUS_KIND_CATCH_WAIT,
        *FIGHTER_STATUS_KIND_CATCH_ATTACK
    ].contains(&status_kind)
}

// claude code: command grabs stop at edges on the ground instead of sliding off. a fighter holding
// someone through the capture link in a status that isn't a common grab hold or throw is in a command
// grab (startups, before anything is caught, still slide off and restart as their aerial version)
pub unsafe fn is_command_grab_holding(boma: &mut BattleObjectModuleAccessor) -> bool {
    if !boma.is_fighter() || is_slide_off_kind(boma.status()) {
        return false;
    }
    LinkModule::get_node_object_id(boma, *LINK_NO_CAPTURE) as u32 != *BATTLE_OBJECT_ID_INVALID as u32
}

// claude code: the statuses of an opponent being held or thrown, told they're still grounded while the
// one holding them is off an edge
pub fn is_held_kind(status_kind: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_CAPTURE_PULLED,
        *FIGHTER_STATUS_KIND_CAPTURE_WAIT,
        *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE,
        *FIGHTER_STATUS_KIND_THROWN
    ].contains(&status_kind)
}

// claude code: the common ground attacks, throws and grab holds that keep going after sliding off an edge
pub fn is_slide_off_kind(status_kind: i32) -> bool {
    is_hold_kind(status_kind) || [
        *FIGHTER_STATUS_KIND_ATTACK,
        *FIGHTER_STATUS_KIND_ATTACK_100,
        *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3,
        *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4_START,
        *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_START,
        *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_START,
        *FIGHTER_STATUS_KIND_ATTACK_LW4,
        *FIGHTER_STATUS_KIND_THROW
    ].contains(&status_kind)
}

// claude code: true while a slid-off move runs in the air. its scripts are told they're still on the
// ground (StatusModule::situation_kind, below), so a throw keeps hold of the opponent and
// plays out, while the fighter really falls
pub unsafe fn is_slide_off_air(boma: &mut BattleObjectModuleAccessor) -> bool {
    if !boma.is_fighter() {
        return false;
    }
    let status_kind = boma.status();
    (VarModule::is_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR) && is_slide_off_kind(status_kind))
    || (VarModule::is_flag(boma.object(), vars::common::instance::SLIDE_OFF_THROWN) && is_held_kind(status_kind))
}

// claude code: keeps a held or thrown opponent attached off an edge. a throw takes the air-throw flag
// HDR's Kirby throws use, and the opponent is told they're still grounded too, like the one holding them
unsafe fn hold_thrown_opponent(boma: &mut BattleObjectModuleAccessor) {
    let status_kind = boma.status();
    if status_kind == *FIGHTER_STATUS_KIND_THROW {
        boma.on_flag(*FIGHTER_STATUS_THROW_FLAG_START_AIR);
    } else if !is_hold_kind(status_kind) {
        return;
    }
    let opponent_id = LinkModule::get_node_object_id(boma, *LINK_NO_CAPTURE) as u32;
    if opponent_id == *BATTLE_OBJECT_ID_INVALID as u32 {
        return;
    }
    let opponent = &mut *sv_battle_object::module_accessor(opponent_id);
    if opponent.is_fighter() {
        VarModule::on_flag(opponent.object(), vars::common::instance::SLIDE_OFF_THROWN);
    }
}

// gravity and fall speed cap for a move that slid off
unsafe fn slide_off_air_physics(boma: &mut BattleObjectModuleAccessor, speed_y: f32) {
    let air_speed_y_stable = boma.get_param_float("air_speed_y_stable", "");
    air_physics(boma, speed_y, air_speed_y_stable);
}

// claude code: a move that just slid off starts falling from a standstill
unsafe fn start_slide_off_air(boma: &mut BattleObjectModuleAccessor) {
    VarModule::on_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR);
    VarModule::set_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y, 0.0);
    slide_off_air_physics(boma, 0.0);
    hold_thrown_opponent(boma);
}

// claude code: keeps a slid-off move falling when it moves on to its next status (like a jab
// restarting), which resets ground correction and gravity, caps the fall at the fighter's fall
// speed, and remembers it for the next status
pub unsafe fn keep_slide_off_air(boma: &mut BattleObjectModuleAccessor) {
    hold_thrown_opponent(boma);
    if GroundModule::get_correct(boma) != *GROUND_CORRECT_KIND_AIR
    || !KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) {
        let speed_y = VarModule::get_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y);
        slide_off_air_physics(boma, speed_y);
    }
    let gravity = boma.get_gravity_energy() as *mut smash::app::FighterKineticEnergyGravity;
    let air_speed_y_stable = boma.get_param_float("air_speed_y_stable", "");
    let speed_y = lua_bind::KineticEnergy::get_speed_y(gravity as *mut smash::app::KineticEnergy);
    if speed_y < -air_speed_y_stable {
        lua_bind::FighterKineticEnergyGravity::set_speed(gravity, -air_speed_y_stable);
    }
    VarModule::set_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y, speed_y.max(-air_speed_y_stable));
}

// claude code: a slid-off move's scripts read the situation from the global table too, so it says
// ground there as well (see function_hooks/lua_bind_hook.rs, is_slide_off_air)
pub unsafe fn slide_off_ground_globals(fighter: &mut L2CFighterCommon) {
    if is_slide_off_air(fighter.boma()) {
        fighter.global_table[globals::SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
        fighter.global_table[globals::PREV_SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
    }
}

// claude code: runs a slid-off move in the air (function_hooks/lua_bind_hook.rs). attacks end in a fall
// once they can be cancelled, throws play out. touching down, attacks land and throws carry on grounded
pub unsafe extern "C" fn slide_off_air(fighter: &mut L2CFighterCommon) {
    if !is_held_kind(fighter.status()) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::SLIDE_OFF_THROWN);
    }
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::SLIDE_OFF_AIR) {
        return;
    }
    let status_kind = fighter.status();
    if !is_slide_off_kind(status_kind) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::SLIDE_OFF_AIR);
        return;
    }
    // throws and grab holds carry on grounded on touching down
    let is_throw = status_kind == *FIGHTER_STATUS_KIND_THROW || is_hold_kind(status_kind);
    if GroundModule::is_touch(fighter.module_accessor, *GROUND_TOUCH_FLAG_DOWN as u32) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::SLIDE_OFF_AIR);
        if is_throw {
            GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
            KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        } else {
            fighter.change_status_req(*FIGHTER_STATUS_KIND_LANDING, false);
        }
        return;
    }
    // attacks and throws fall once cancellable (a throw's opponent is gone by then). holds play out
    if !is_hold_kind(status_kind)
    && (MotionModule::is_end(fighter.module_accessor) || CancelModule::is_enable_cancel(fighter.module_accessor)) {
        fighter.change_status_req(*FIGHTER_STATUS_KIND_FALL, false);
        return;
    }
    keep_slide_off_air(fighter.boma());
}

// claude code: slide-off physics for statuses slide_off_air doesn't know: a slotted moveset's own
// statuses (and vanilla specials) slide off edges too, but never ask for FALL, so they would drift on at
// ground height. a status that asked to stop at edges (EDGE_STOP_SLIPPED, lua_bind_hook.rs) and is
// in the air gets the same gravity and fall speed cap a slid-off attack gets, every frame (its own
// code may switch them back off). touching down puts it back on ground correction
pub unsafe extern "C" fn slide_off_own_status(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let started = VarModule::is_flag(object, vars::common::status::SLID_OFF_OWN_STATUS);
    // a command grab that catches someone partway through a status already had its edge stop turned
    // into plain ground correction when the status began: it gets the edge stop back once it holds them
    if !started
    && VarModule::is_flag(object, vars::common::status::EDGE_STOP_SLIPPED)
    && fighter.is_situation(*SITUATION_KIND_GROUND)
    && GroundModule::get_correct(fighter.module_accessor) == *GROUND_CORRECT_KIND_GROUND
    && is_command_grab_holding(fighter.boma()) {
        GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        return;
    }
    if VarModule::is_flag(object, vars::common::instance::SLIDE_OFF_AIR)
    || modes::is_airborne(fighter.boma())
    || modes::is_faux_ground(fighter.boma())
    || (!started && !VarModule::is_flag(object, vars::common::status::EDGE_STOP_SLIPPED)) {
        return;
    }
    if !started {
        // a grab hold that slid off without asking for a status keeps hold and falls, like a throw
        let status_kind = fighter.status();
        if is_hold_kind(status_kind)
        && fighter.is_situation(*SITUATION_KIND_AIR)
        && GroundModule::get_correct(fighter.module_accessor) != *GROUND_CORRECT_KIND_AIR {
            start_slide_off_air(fighter.boma());
            return;
        }
        // one frame's grace: a status that handles leaving the ground itself (vanilla specials switch
        // to their air version) will have put itself on air correction by then and is left alone
        if !fighter.is_situation(*SITUATION_KIND_AIR)
        || StatusModule::is_situation_changed(fighter.module_accessor)
        || GroundModule::get_correct(fighter.module_accessor) == *GROUND_CORRECT_KIND_AIR
        || is_slide_off_kind(fighter.status()) {
            return;
        }
        VarModule::on_flag(object, vars::common::status::SLID_OFF_OWN_STATUS);
        VarModule::set_float(object, vars::common::instance::SLIDE_OFF_SPEED_Y, 0.0);
        let fall_speed = fighter.get_param_float("air_speed_y_stable", "");
        function_hooks::air_physics(fighter.boma(), 0.0, fall_speed);
        return;
    }
    if GroundModule::is_touch(fighter.module_accessor, *GROUND_TOUCH_FLAG_DOWN as u32) {
        VarModule::off_flag(object, vars::common::status::SLID_OFF_OWN_STATUS);
        GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
        KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        return;
    }
    keep_slide_off_air(fighter.boma());
}

// claude code: status requests around sliding off. a move that just slid off asks for FALL: ground
// moves keep going (start_slide_off_air), specials restart as their aerial version
// (special_restart), anything else falls. while one runs, its own next statuses go through,
// standing/moving/landing ones become FALL, and anything else (getting hit, a special) just ends it.
// Err = no say
unsafe fn slide_off_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Result<Option<i32>, ()> {
    if VarModule::is_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR) {
        if is_slide_off_kind(status_kind) {
            return Err(());
        }
        VarModule::off_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR);
        // a hold ending (grab timer, opponent breaking out) lets go the vanilla way
        if status_kind == *FIGHTER_STATUS_KIND_CATCH_CUT && is_hold_kind(boma.status()) {
            return Err(());
        }
        if [
            *FIGHTER_STATUS_KIND_FALL,
            *FIGHTER_STATUS_KIND_WAIT,
            *FIGHTER_STATUS_KIND_WALK,
            *FIGHTER_STATUS_KIND_DASH,
            *FIGHTER_STATUS_KIND_RUN,
            *FIGHTER_STATUS_KIND_RUN_BRAKE,
            *FIGHTER_STATUS_KIND_TURN,
            *FIGHTER_STATUS_KIND_TURN_DASH,
            *FIGHTER_STATUS_KIND_TURN_RUN,
            *FIGHTER_STATUS_KIND_TURN_RUN_BRAKE,
            *FIGHTER_STATUS_KIND_SQUAT,
            *FIGHTER_STATUS_KIND_SQUAT_WAIT,
            *FIGHTER_STATUS_KIND_SQUAT_RV,
            *FIGHTER_STATUS_KIND_SQUAT_F,
            *FIGHTER_STATUS_KIND_SQUAT_B,
            *FIGHTER_STATUS_KIND_LANDING,
            *FIGHTER_STATUS_KIND_LANDING_LIGHT,
            *FIGHTER_STATUS_KIND_JUMP_SQUAT,
            *FIGHTER_STATUS_KIND_GUARD_ON,
            *FIGHTER_STATUS_KIND_GUARD,
            *FIGHTER_STATUS_KIND_CATCH_CUT
        ].contains(&status_kind) {
            return Ok(Some(*FIGHTER_STATUS_KIND_FALL));
        }
        return Err(());
    }
    // a hold that slid off asks to let go with CATCH_JUMP (vanilla CatchPull/CatchWait/CatchAttack
    // mains, on SITUATION_KIND_AIR): it keeps hold instead. its looping motion can read as ended, so
    // that check is skipped for holds. throws ask for CATCH_JUMP in the air too (THROW 0x40 -> CATCH_JUMP 0x3f)
    // claude code: a special started on the ground that slid off and asks for any status at all (FALL,
    // or its own status, like Bowser's SPECIAL_HI_G) restarts as its aerial version instead. a request
    // for a generic special is the restart itself, so it goes through, and so does getting hit
    if boma.is_situation(*SITUATION_KIND_AIR)
    && StatusModule::is_situation_changed(boma)
    && special_used_flag(status_kind).is_none()
    && (status_kind >= *FIGHTER_STATUS_KIND_SPECIAL_N
        || status_kind == *FIGHTER_STATUS_KIND_FALL
        || status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL) {
        if let Some(last) = special_restart(boma) {
            return Ok(filter_status_request(boma, last));
        }
    }
    let current = boma.status();
    let is_hold = is_hold_kind(current);
    let lets_go = is_hold || boma.is_status(*FIGHTER_STATUS_KIND_THROW);
    if status_kind != *FIGHTER_STATUS_KIND_FALL
    && !(lets_go && status_kind == *FIGHTER_STATUS_KIND_CATCH_JUMP) {
        return Err(());
    }
    if !boma.is_situation(*SITUATION_KIND_AIR) {
        return Err(());
    }
    if is_hold || (is_slide_off_kind(boma.status()) && !MotionModule::is_end(boma)) {
        start_slide_off_air(boma);
        return Ok(None);
    }
    Err(())
}

// claude code: the special to restart as its aerial version after sliding off, if any. it has to have
// started on the ground (IN_SPECIAL). edge momentum shifting keeps the ground speed it slid off with
// (EDGE_MOMENTUM_X, opff.rs)
unsafe fn special_restart(boma: &mut BattleObjectModuleAccessor) -> Option<i32> {
    if !VarModule::is_flag(boma.object(), vars::common::instance::IN_SPECIAL)
    || boma.status() < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return None;
    }
    let last = VarModule::get_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND);
    if !restarts_in_air(boma, last) {
        return None;
    }
    let speed_x = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL);
    VarModule::set_float(boma.object(), vars::common::instance::EDGE_MOMENTUM_X, speed_x);
    Some(last)
}

// claude code: whether a special that slid off may restart as its aerial version. it has to still be in
// its opening status: the generic one, or the own status it split into on its first frame (Bowser's
// SPECIAL_HI_G). an ending status (Falcon's SPECIAL_S_END, SPECIAL_LW_END) would start the whole move
// over, so it falls. one that's finished or cancellable is ending too
unsafe fn restarts_in_air(boma: &mut BattleObjectModuleAccessor, special: i32) -> bool {
    let split = VarModule::get_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND);
    special_used_flag(special).is_some()
    && (boma.is_status(special) || (split != 0 && boma.is_status(split)))
    && !MotionModule::is_end(boma)
    && !CancelModule::is_enable_cancel(boma)
}

// claude code: airdodges, spotdodges and rolls are removed. the dodge inputs are switched off
// (is_enable_transition_term_hook, transition.rs), so a dodge request that still gets here is a move
// ending itself into one it stored (shield-cancelling a charge, for one). refusing that left them
// stuck, so it becomes FALL in the air or WAIT on the ground. Some(kind) = change into kind, None =
// not a dodge
unsafe fn removed_dodge_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    if ![
        *FIGHTER_STATUS_KIND_ESCAPE_AIR,
        *FIGHTER_STATUS_KIND_ESCAPE,
        *FIGHTER_STATUS_KIND_ESCAPE_F,
        *FIGHTER_STATUS_KIND_ESCAPE_B
    ].contains(&status_kind) {
        return None;
    }
    if boma.is_situation(*SITUATION_KIND_GROUND) {
        Some(*FIGHTER_STATUS_KIND_WAIT)
    } else {
        Some(*FIGHTER_STATUS_KIND_FALL)
    }
}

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

    if status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL {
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
    let is_landed = !fighter.is_situation(*SITUATION_KIND_AIR) && !modes::is_airborne(fighter.boma());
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

// claude code: filter for every status request. Some(kind) = change into kind, None = block it.
// slid-off moves are handled first; each generic special that starts is remembered in
// LAST_SPECIAL_KIND (and IN_SPECIAL, from the ground), locked specials are refused, and FALL_SPECIAL
// becomes FALL
pub unsafe fn filter_status_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    // claude code: faux air's jumps, platform drops and falls go last (modes.rs)
    let status_kind = filter_common_request(boma, status_kind)?;
    modes::faux_air_request(boma, status_kind)
}

// redirects or refuses common status requests (removed dodges, slid-off moves, holds)
unsafe fn filter_common_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    if !boma.is_fighter() {
        return Some(status_kind);
    }
    if too_many_requests(boma) {
        return None;
    }
    // claude code: a tether latched onto a wall doesn't grab a ledge (general_statuses/lasso.rs)
    let status_kind = general_statuses::lasso::ledge_request(boma, status_kind)?;
    let status_kind = standard_grab_request(boma, status_kind);
    // claude code: slippery ground moves (see slide_off_request)
    if let Ok(result) = slide_off_request(boma, status_kind) {
        return result;
    }
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        VarModule::off_flag(boma.object(), vars::common::instance::IN_SPECIAL);
    }
    // claude code: a generic special handing over to its own status on its first frame is a ground/air
    // split (Bowser's SPECIAL_HI -> SPECIAL_HI_G), still the opening (restarts_in_air)
    else if special_used_flag(status_kind).is_none()
    && special_used_flag(boma.status()).is_some()
    && boma.status_frame() <= 1 {
        VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND, status_kind);
    }
    if let Some(flag) = special_used_flag(status_kind) {
        if VarModule::is_flag(boma.object(), flag) {
            return None;
        }
        VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND, 0);
        VarModule::set_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND, status_kind);
        general_statuses::walljump::note_special_start(boma, status_kind);
        // claude code: only from the ground, so a special's landing can't restart it, and neither can a
        // restart that asks to fall right away (a special with no aerial version), which would loop
        let is_grounded = boma.is_situation(*SITUATION_KIND_GROUND);
        VarModule::set_flag(boma.object(), vars::common::instance::IN_SPECIAL, is_grounded);
    }
    else if status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL {
        lock_last_special(boma);
        return Some(*FIGHTER_STATUS_KIND_FALL);
    }
    Some(status_kind)
}

// claude code: dash grabs and pivot grabs are the standing grab. a pivot grab turns the fighter around
// first, so the standing grab comes out facing back
unsafe fn standard_grab_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> i32 {
    if [
        *FIGHTER_STATUS_KIND_CATCH_DASH,
        *FIGHTER_STATUS_KIND_CATCH_TURN
    ].contains(&status_kind) {
        return *FIGHTER_STATUS_KIND_CATCH;
    }
    status_kind
}

// claude code: crash guard. Ultimate runs a status change within the same frame, so two statuses that
// each ask for the other on their first frame loop forever and overflow the stack. no real chain asks
// for anywhere near 32 changes in one frame, so past that every request that frame is refused: a loop
// stalls a frame instead of crashing. the count is reset every frame from sys_line (opff.rs)
const MAX_REQUESTS_PER_FRAME: i32 = 32;

// counts this frame's status requests; true past MAX_REQUESTS_PER_FRAME
unsafe fn too_many_requests(boma: &mut BattleObjectModuleAccessor) -> bool {
    let count = VarModule::get_int(boma.object(), vars::common::instance::STATUS_REQUESTS_THIS_FRAME) + 1;
    VarModule::set_int(boma.object(), vars::common::instance::STATUS_REQUESTS_THIS_FRAME, count);
    count > MAX_REQUESTS_PER_FRAME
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

// ground correction kind: airborne mode forces air correction
#[skyline::hook(replace=GroundModule::correct)]
unsafe fn correct_hook(boma: &mut BattleObjectModuleAccessor, kind: GroundCorrectKind) -> u64 {
    if modes::is_airborne(boma) {
        return original!()(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    }
    if is_edge_slip_status(boma) {
        return original!()(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
    }
    if boma.is_fighter() {
        note_edge_stop(boma, kind.0);
        let kind = slide_off_correct_kind(boma, kind.0);
        return original!()(boma, GroundCorrectKind(kind));
    }
    original!()(boma, kind)
}

// claude code: statuses that set their ground correction mid-status (grabs among them) get the same
// slippery correction as GroundModule::correct
#[skyline::hook(replace=GroundModule::set_correct)]
unsafe fn set_correct_hook(boma: &mut BattleObjectModuleAccessor, kind: GroundCorrectKind) {
    if modes::is_airborne(boma) {
        return original!()(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    }
    if boma.is_fighter() {
        note_edge_stop(boma, kind.0);
        let kind = slide_off_correct_kind(boma, kind.0);
        return original!()(boma, GroundCorrectKind(kind));
    }
    original!()(boma, kind)
}

// status init settings: edge slips, turns and slid-off moves get their ground correction here
#[skyline::hook(replace=StatusModule::init_settings)]
unsafe fn init_settings_hook(boma: &mut BattleObjectModuleAccessor, mut situation: smash::app::SituationKind, mut kinetic_type: i32, mut ground_correct_kind: u32, ground_cliff_check_kind: smash::app::GroundCliffCheckKind, jostle: bool, keep_flag: i32, keep_int: i32, keep_float: i32, arg10: i32) -> u64 {
    let asked_correct = ground_correct_kind as i32;
    if is_edge_slip_status(boma)
    || (boma.is_fighter() && boma.is_situation(*SITUATION_KIND_GROUND) && boma.is_status(*FIGHTER_STATUS_KIND_TURN)) {
        ground_correct_kind = *GROUND_CORRECT_KIND_GROUND as u32;
    }

    // claude code: a slid-off move's next status keeps its air situation and correction
    if is_slide_off_air(boma) {
        situation = smash::app::SituationKind(*SITUATION_KIND_NONE);
        ground_correct_kind = *GROUND_CORRECT_KIND_AIR as u32;
    }

    // claude code: faux air's ground statuses stay in the air (modes.rs)
    modes::faux_air_init_settings(boma, &mut situation, &mut ground_correct_kind);

    if boma.is_fighter() {
        if boma.is_prev_situation(*SITUATION_KIND_AIR)
        && (situation.0 == *SITUATION_KIND_GROUND || (boma.is_situation(*SITUATION_KIND_GROUND) && situation.0 == *SITUATION_KIND_NONE))
        && kinetic_type == *FIGHTER_KINETIC_TYPE_MOTION {
            kinetic_type = *FIGHTER_KINETIC_TYPE_MOTION_IGNORE_NORMAL;
        }
        JostleModule::set_team(boma, 0);
        ground_correct_kind = slide_off_correct_kind(boma, ground_correct_kind as i32) as u32;
    }

    if VarModule::has_var_module(boma.object()) {
        let mut mask = 0;
        if keep_flag != *FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_FLAG {
            mask += VarModule::RESET_STATUS_FLAG;
        }
        if keep_int != *FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_INT {
            mask += VarModule::RESET_STATUS_INT + VarModule::RESET_STATUS_INT64;
        }
        if keep_float != *FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_FLOAT {
            mask += VarModule::RESET_STATUS_FLOAT;
        }
        VarModule::reset(boma.object(), mask);
    }
    note_edge_stop(boma, asked_correct);

    let ret = original!()(boma, situation, kinetic_type, ground_correct_kind, ground_cliff_check_kind, jostle, keep_flag, keep_int, keep_float, arg10);
    modes::keep_falling(boma);
    ret
}

// status requests from scripts: filtered the same way as common requests
#[skyline::hook(replace=StatusModule::change_status_request_from_script)]
unsafe fn change_status_request_from_script_hook(boma: &mut BattleObjectModuleAccessor, status_kind: i32, clear_buffer: bool) -> u64 {
    let mut status_kind = status_kind;
    if boma.is_fighter() {
        // claude code: pummels are removed, but a CPU's grab plan waits on them, so CPUs keep theirs
        // (is_cpu, mod.rs) rather than holding the grab forever
        if status_kind == *FIGHTER_STATUS_KIND_CATCH_ATTACK && !is_cpu(boma) {
            return 0;
        }
        if let Some(kind) = removed_dodge_request(boma, status_kind) {
            status_kind = kind;
        }
    }
    let clear_buffer = clear_buffer && !modes::keeps_buffer(boma, status_kind);
    // claude code: universal no special fall (FALL_SPECIAL -> FALL, locked specials blocked)
    let status_kind = match filter_status_request(boma, status_kind) {
        Some(kind) => kind,
        None => return 0
    };
    original!()(boma, status_kind, clear_buffer)
}

// claude code: non-script status requests get the same filter as change_status_request_from_script
#[skyline::hook(replace = StatusModule::change_status_request)]
unsafe fn change_status_request_hook(boma: &mut BattleObjectModuleAccessor, status_kind: i32, clear_buffer: bool) -> u64 {
    let clear_buffer = clear_buffer && !modes::keeps_buffer(boma, status_kind);
    match filter_status_request(boma, status_kind) {
        Some(kind) => original!()(boma, kind, clear_buffer),
        None => 0
    }
}

// cliff entry: only a latched tether may grab
#[skyline::hook(replace = GroundModule::can_entry_cliff)]
unsafe fn can_entry_cliff_hook(boma: &mut BattleObjectModuleAccessor) -> bool {
    // claude code: no ledges, but a tether latched onto a wall may grab it (general_statuses/lasso.rs). keep
    // it to this one hook: a second one is wrapped by this and never runs
    general_statuses::lasso::is_latched(boma)
}

// change_kinetic passthrough
#[skyline::hook(replace=KineticModule::change_kinetic)]
unsafe fn change_kinetic_hook(boma: &mut BattleObjectModuleAccessor, kinetic_type: i32) -> i32 {
    original!()(boma, kinetic_type)
}

// situation kind: slid-off moves and faux air's ground statuses report the ground
#[skyline::hook(replace = StatusModule::situation_kind)]
unsafe fn situation_kind_replace(boma: &mut smash::app::BattleObjectModuleAccessor) -> i32 {
    // claude code: a slid-off move's scripts still see the ground (lua_bind_hook::is_slide_off_air)
    // claude code: faux air's ground statuses do too (modes.rs)
    if lua_bind_hook::is_slide_off_air(boma) || modes::is_faux_ground(boma) {
        return *SITUATION_KIND_GROUND;
    }
    original!()(boma)
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        correct_hook,
        set_correct_hook,
        init_settings_hook,
        change_status_request_from_script_hook,
        change_status_request_hook,
        can_entry_cliff_hook,
        change_kinetic_hook,
        situation_kind_replace
    );
}
