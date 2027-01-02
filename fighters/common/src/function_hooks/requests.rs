// requests: status changes, transition terms and turbo
use super::*;

// lua bind hooks: ground correction, status requests, status init and the situation kind, the module calls Divergence
// changes for every fighter. sliding off edges is general_statuses/slide_off.rs, special fall specials.rs

// claude code: airdodges, spotdodges and rolls are removed. the dodge inputs are switched off
// (is_enable_transition_term_hook, requests.rs), so a dodge request that still gets here is a move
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

// claude code: filter for every status request. Some(kind) = change into kind, None = block it.
// slid-off moves are handled first; each generic special that starts is remembered in
// LAST_SPECIAL_KIND (and IN_SPECIAL, from the ground), locked specials are refused, and FALL_SPECIAL
// becomes FALL
pub unsafe fn filter_status_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    if !boma.is_fighter() {
        return Some(status_kind);
    }
    // counts this frame's status requests, and refuses any past MAX_REQUESTS_PER_FRAME
    let count = VarModule::get_int(boma.object(), vars::common::instance::STATUS_REQUESTS_THIS_FRAME) + 1;
    VarModule::set_int(boma.object(), vars::common::instance::STATUS_REQUESTS_THIS_FRAME, count);
    if count > VarModule::get_int(boma.object(), vars::common::tuning::MAX_REQUESTS_PER_FRAME) {
        return None;
    }
    // specials an edit or a mode took away (general_statuses/specials.rs)
    let status_kind = general_statuses::specials::special_request(boma, status_kind)?;
    // claude code: a tether latched onto a wall doesn't grab a ledge (general_statuses/grab.rs)
    let status_kind = general_statuses::grab::ledge_request(boma, status_kind)?;
    // dash grabs and pivot grabs are the standing grab. a pivot grab turns the fighter around
    // first, so the standing grab comes out facing back
    let status_kind = if [
        *FIGHTER_STATUS_KIND_CATCH_DASH,
        *FIGHTER_STATUS_KIND_CATCH_TURN
    ].contains(&status_kind) {
        *FIGHTER_STATUS_KIND_CATCH
    } else {
        status_kind
    };
    // claude code: a grab's end is a throw, not a release (general_statuses/grab.rs)
    if general_statuses::grab::is_release_refused(boma, status_kind) {
        return None;
    }
    let status_kind = general_statuses::grab::throw_request(boma, status_kind);
    // claude code: a platform cancel always lands in LANDING_LIGHT (platform_cancel, opff.rs)
    let status_kind = if status_kind == *FIGHTER_STATUS_KIND_LANDING
    && VarModule::is_flag(boma.object(), vars::common::instance::PLAT_CANCEL_LAND) {
        *FIGHTER_STATUS_KIND_LANDING_LIGHT
    } else {
        status_kind
    };
    // claude code: slippery ground moves (see slide_off_request)
    if let Ok(result) = general_statuses::slide_off::slide_off_request(boma, status_kind) {
        return result;
    }
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        VarModule::off_flag(boma.object(), vars::common::instance::IN_SPECIAL);
    }
    // claude code: a generic special handing over to its own status on its first frame is a ground/air
    // split (Bowser's SPECIAL_HI -> SPECIAL_HI_G), still the opening
    else if general_statuses::specials::special_used_flag(status_kind).is_none()
    && general_statuses::specials::special_used_flag(boma.status()).is_some()
    && boma.status_frame() <= 1 {
        VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND, status_kind);
    }
    if let Some(flag) = general_statuses::specials::special_used_flag(status_kind) {
        if VarModule::is_flag(boma.object(), flag) {
            return None;
        }
        VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND, 0);
        VarModule::set_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND, status_kind);
        general_statuses::air::note_special_start(boma, status_kind);
        // claude code: only from the ground, so a special's landing can't restart it, and neither can a
        // restart that asks to fall right away (a special with no aerial version), which would loop
        let is_grounded = boma.is_situation(*SITUATION_KIND_GROUND);
        VarModule::set_flag(boma.object(), vars::common::instance::IN_SPECIAL, is_grounded);
    }
    else if status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL {
        general_statuses::specials::lock_last_special(boma);
        return Some(*FIGHTER_STATUS_KIND_FALL);
    }
    // claude code: a motion input special was asked for (requests.rs, the status request filter): its B-reverse
    // window opens if it's in the air
    'note_start: {
        if !crate::fighters::common::general_statuses::specials::is_command_special(boma, status_kind) {
            break 'note_start;
        }
        let window = if boma.is_situation(*SITUATION_KIND_AIR) { boma.get_param_int("common", "status_start_turn_frame") } else { 0 };
        VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_TURN_FRAME, window);
    }
    Some(status_kind)
}

// claude code: crash guard. Ultimate runs a status change within the same frame, so two statuses that
// each ask for the other on their first frame loop forever and overflow the stack. no real chain asks
// for anywhere near 32 changes in one frame, so past that every request that frame is refused: a loop
// stalls a frame instead of crashing. the count is reset every frame from sys_line (opff.rs)

// ground correction kind: edge slips stay grounded, everything else gets slippery correction
#[skyline::hook(replace=GroundModule::correct)]
unsafe fn correct_hook(boma: &mut BattleObjectModuleAccessor, kind: GroundCorrectKind) -> u64 {
    if general_statuses::slide_off::is_edge_slip_status(boma) {
        return original!()(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
    }
    if boma.is_fighter() {
        general_statuses::slide_off::note_edge_stop(boma, kind.0);
        let kind = general_statuses::slide_off::slide_off_correct_kind(boma, kind.0);
        return original!()(boma, GroundCorrectKind(kind));
    }
    original!()(boma, kind)
}

// claude code: statuses that set their ground correction mid-status (grabs among them) get the same
// slippery correction as GroundModule::correct
#[skyline::hook(replace=GroundModule::set_correct)]
unsafe fn set_correct_hook(boma: &mut BattleObjectModuleAccessor, kind: GroundCorrectKind) {
    if boma.is_fighter() {
        general_statuses::slide_off::note_edge_stop(boma, kind.0);
        let kind = general_statuses::slide_off::slide_off_correct_kind(boma, kind.0);
        return original!()(boma, GroundCorrectKind(kind));
    }
    original!()(boma, kind)
}

// status init settings: edge slips, turns and slid-off moves get their ground correction here
#[skyline::hook(replace=StatusModule::init_settings)]
unsafe fn init_settings_hook(boma: &mut BattleObjectModuleAccessor, mut situation: smash::app::SituationKind, mut kinetic_type: i32, mut ground_correct_kind: u32, ground_cliff_check_kind: smash::app::GroundCliffCheckKind, jostle: bool, keep_flag: i32, keep_int: i32, keep_float: i32, arg10: i32) -> u64 {
    let asked_correct = ground_correct_kind as i32;
    if general_statuses::slide_off::is_edge_slip_status(boma)
    || (boma.is_fighter() && boma.is_situation(*SITUATION_KIND_GROUND) && boma.is_status(*FIGHTER_STATUS_KIND_TURN)) {
        ground_correct_kind = *GROUND_CORRECT_KIND_GROUND as u32;
    }

    // claude code: a slid-off move's next status keeps its air situation and correction, and so does a flying throw begun in the air
    if general_statuses::slide_off::is_slide_off_air(boma)
    || (boma.is_fighter() && boma.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY) && boma.is_situation(*SITUATION_KIND_AIR)) {
        situation = smash::app::SituationKind(*SITUATION_KIND_NONE);
        ground_correct_kind = *GROUND_CORRECT_KIND_AIR as u32;
    }

    if boma.is_fighter() {
        if boma.is_prev_situation(*SITUATION_KIND_AIR)
        && (situation.0 == *SITUATION_KIND_GROUND || (boma.is_situation(*SITUATION_KIND_GROUND) && situation.0 == *SITUATION_KIND_NONE))
        && kinetic_type == *FIGHTER_KINETIC_TYPE_MOTION {
            kinetic_type = *FIGHTER_KINETIC_TYPE_MOTION_IGNORE_NORMAL;
        }
        JostleModule::set_team(boma, 0);
        ground_correct_kind = general_statuses::slide_off::slide_off_correct_kind(boma, ground_correct_kind as i32) as u32;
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
    general_statuses::slide_off::note_edge_stop(boma, asked_correct);
    // claude code: after the reset above, which clears the last status's flags
    kinetic_type = general_statuses::specials::free_fall_kinetic(boma, kinetic_type);
    // claude code: a footstooled foe drifts like a normal fall
    kinetic_type = general_statuses::air::free_drift_kinetic(boma, kinetic_type);

    original!()(boma, situation, kinetic_type, ground_correct_kind, ground_cliff_check_kind, jostle, keep_flag, keep_int, keep_float, arg10)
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
        // claude code: a held button's repeat can't change the status (requests.rs)
        if is_repeat_request(boma, status_kind) {
            return 0;
        }
        if let Some(kind) = removed_dodge_request(boma, status_kind) {
            status_kind = kind;
        }
    }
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
    match filter_status_request(boma, status_kind) {
        Some(kind) => original!()(boma, kind, clear_buffer),
        None => 0
    }
}

// the status a pre status hands over to, which no request goes through: Steve's neutral special picks mining this way
// (general_statuses/specials.rs)
#[skyline::hook(replace = StatusModule::set_status_kind_interrupt)]
unsafe fn set_status_kind_interrupt_hook(boma: &mut BattleObjectModuleAccessor, status_kind: i32) {
    let status_kind = if boma.is_fighter() {
        general_statuses::specials::mining_request(boma, status_kind)
    } else {
        status_kind
    };
    original!()(boma, status_kind)
}

// cliff entry: only a latched tether may grab
#[skyline::hook(replace = GroundModule::can_entry_cliff)]
unsafe fn can_entry_cliff_hook(boma: &mut BattleObjectModuleAccessor) -> bool {
    // claude code: no ledges, but a tether latched onto a wall may grab it (general_statuses/grab.rs). keep
    // it to this one hook: a second one is wrapped by this and never runs
    general_statuses::grab::is_latched(boma)
}

// change_kinetic: specials that only stall fall freely instead (general_statuses/specials.rs)
#[skyline::hook(replace=KineticModule::change_kinetic)]
unsafe fn change_kinetic_hook(boma: &mut BattleObjectModuleAccessor, kinetic_type: i32) -> i32 {
    let kinetic_type = general_statuses::specials::free_fall_kinetic(boma, kinetic_type);
    original!()(boma, kinetic_type)
}

// situation kind: slid-off moves report the ground
#[skyline::hook(replace = StatusModule::situation_kind)]
unsafe fn situation_kind_replace(boma: &mut smash::app::BattleObjectModuleAccessor) -> i32 {
    // claude code: a slid-off move's scripts still see the ground (general_statuses::slide_off::is_slide_off_air)
    if general_statuses::slide_off::is_slide_off_air(boma) {
        return *SITUATION_KIND_GROUND;
    }
    original!()(boma)
}

// transition hooks: turns off the transitions for features Divergence removes (ledges, dodges)

// transition term check: switches off ledge and dodge transitions for every fighter
#[skyline::hook(replace = WorkModule::is_enable_transition_term)]
unsafe fn is_enable_transition_term_hook(boma: &mut BattleObjectModuleAccessor, flag: i32) -> bool {
    if !boma.is_fighter() {
        return original!()(boma, flag);
    }
    if [
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CLIFF_CATCH,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_CLIFF_ATTACK,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_CLIFF_ESCAPE,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_CLIFF_JUMP,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_CLIFF_JUMP_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_CLIFF_SPEICAL,
        // claude code: dodges are removed, so their inputs are switched off here, before any status
        // acts on them, for everyone (CPUs included). refusing the request alone (removed_dodge_request,
        // requests.rs) is too late: the status that asked has already been told it changed and
        // skips the rest of its frame
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_F,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_B,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ESCAPE_AIR,
        // claude code: teching is removed: every tech (floor, roll, wall, walltech jump, ceiling) is
        // switched off here, so a launch into a surface always bounces or lands. the defender's
        // answer is DI, drift DI and SDI on the bounce instead (general_statuses/damage.rs)
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE_FB,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE_WALL,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE_WALL_JUMP,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE_WALL_JUMP_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_PASSIVE_CEIL,
    ].contains(&flag) {
        return false;
    }
    // claude code: a broken shield is gone until respawn (general_statuses/shield.rs)
    if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_GUARD_ON, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_GUARD].contains(&flag)
    && general_statuses::shield::is_shield_broken(boma) {
        return false;
    }
    // claude code: no getups from a forced knockdown (general_statuses/damage.rs)
    if (boma.is_fighter()
        && flag == *FIGHTER_STATUS_TRANSITION_TERM_ID_DOWN_STAND) {
        return false;
    }
    // specials an edit or a mode took away (general_statuses/specials.rs)
    if crate::fighters::common::general_statuses::specials::special_of_term(flag).map_or(false, |special| crate::fighters::common::general_statuses::specials::is_special_refused(boma, special)) {
        return false;
    }
    // claude code: specials locked this airtime (universal no special fall)
    if general_statuses::specials::is_special_term_locked(boma, flag) {
        return false;
    }
    // claude code: a special a wall jump gave back (general_statuses/air.rs)
    if general_statuses::air::is_term_forced(boma, flag) {
        return true;
    }
    original!()(boma, flag)
}

// hdr: HDR's version (fighters/common/src/function_hooks/transition.rs)
#[skyline::hook(replace=WorkModule::enable_transition_term)]
unsafe fn enable_transition_term_hook(boma: &mut BattleObjectModuleAccessor, flag: i32) -> bool {
    if flag == *FIGHTER_STATUS_TRANSITION_TERM_ID_DASH_TO_RUN {
        VarModule::on_flag(boma.object(), vars::common::status::IS_DASH_TO_RUN_FRAME);
    }
    original!()(boma, flag)
}

// claude code: turbo. holding attack or special mashes it, only for the move that's out. a script that asks "was this button
// just pressed?" is told yes every few frames (Luigi's Cyclone, Mach Tornado), and nothing else hears of it: no command, no
// buffer, so a held button never starts a move. if the script wants to change status over it (a charge's release), the change
// is refused, and that status gets no more of them. nothing repeats while the C-stick is used, since it presses attack or
// special of its own

// a fighter's inputs for this frame (main 0x6b92c0, FighterControlModuleImpl's update), before any of its scripts run: counts
// how long attack or special has been held, and whether that's a repeat
#[skyline::hook(offset = 0x6b92c0)]
unsafe fn update_control(module: *const *mut BattleObjectModuleAccessor, arg: u64) {
    original!()(module, arg);
    let boma = &mut **module.add(1);
    let object = boma.object();
    if !VarModule::has_var_module(object) {
        return;
    }
    // claude code: the attacker's press for a shield cancel (general_statuses/shield.rs), kept from here so none in hitlag is missed
    if boma.is_button_trigger(Buttons::Guard)
    && !boma.is_button_on(Buttons::Catch)
    && AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        VarModule::on_flag(object, vars::common::instance::SHIELD_CANCEL_BUFFERED);
    }
    let buttons = Buttons::AttackAll | Buttons::SpecialAll;
    let is_held = boma.is_button_on(buttons) && !boma.is_button_trigger(buttons) && !boma.is_button_on(Buttons::CStickOn);
    let frame = if is_held { VarModule::get_int(object, vars::common::instance::HOLD_FRAME) + 1 } else { 0 };
    VarModule::set_int(object, vars::common::instance::HOLD_FRAME, frame);
    VarModule::set_flag(object, vars::common::instance::HOLD_REPEAT, is_held && frame % VarModule::get_int(object, vars::common::tuning::REPEAT_FRAME) == 0);
    VarModule::off_flag(object, vars::common::instance::HOLD_REPEAT_READ);
}

// a script asking whether a button was just pressed
#[skyline::hook(replace = ControlModule::check_button_trigger)]
unsafe fn check_button_trigger_hook(boma: &mut BattleObjectModuleAccessor, button: i32) -> bool {
    if original!()(boma, button) {
        return true;
    }
    // true for the buttons that repeat
    if ![
        *CONTROL_PAD_BUTTON_ATTACK,
        *CONTROL_PAD_BUTTON_ATTACK_RAW,
        *CONTROL_PAD_BUTTON_SPECIAL,
        *CONTROL_PAD_BUTTON_SPECIAL_RAW,
        *CONTROL_PAD_BUTTON_SPECIAL_RAW2
    ].contains(&button) || !boma.is_fighter() {
        return false;
    }
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::HOLD_REPEAT)
    || VarModule::is_flag(object, vars::common::status::HOLD_REPEAT_OFF)
    || !ControlModule::check_button_on(boma, button)
    || boma.is_status(*FIGHTER_STATUS_KIND_JUMP_SQUAT)
    || [
        *FIGHTER_KIND_MARTH,
        *FIGHTER_KIND_LUCINA,
        *FIGHTER_KIND_ROY,
        *FIGHTER_KIND_CHROM,
        *FIGHTER_KIND_CLOUD,
        *FIGHTER_KIND_SHULK,
        *FIGHTER_KIND_DEMON,
        *FIGHTER_KIND_KOOPAJR,
        *FIGHTER_KIND_LITTLEMAC,
        *FIGHTER_KIND_MIIFIGHTER,
        *FIGHTER_KIND_PALUTENA,
        *FIGHTER_KIND_SZEROSUIT,
        *FIGHTER_KIND_ZELDA,
        *FIGHTER_KIND_PIKMIN,
        *FIGHTER_KIND_BUDDY,
        *FIGHTER_KIND_INKLING
    ].contains(&boma.kind()) {
        return false;
    }
    VarModule::on_flag(object, vars::common::instance::HOLD_REPEAT_READ);
    true
}

// true when a script asks to change status on a frame it was told of a repeat (requests.rs), which also ends the repeats
// for this status. a move ending into standing, falling or landing isn't the button's doing, so it goes through
pub unsafe fn is_repeat_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::HOLD_REPEAT_READ)
    || [
        *FIGHTER_STATUS_KIND_WAIT,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT,
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL,
        *FIGHTER_STATUS_KIND_FALL_SPECIAL,
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
    ].contains(&status_kind) {
        return false;
    }
    VarModule::on_flag(object, vars::common::status::HOLD_REPEAT_OFF);
    true
}

// R.O.B.'s Arm Rotor counts a held button as a press once it's been let go, which a held one never is
pub unsafe extern "C" fn arm_rotor_turbo(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if boma.kind() == *FIGHTER_KIND_ROBOT
    && boma.is_status(*FIGHTER_ROBOT_STATUS_KIND_SPECIAL_S_ATTACK)
    && VarModule::is_flag(fighter.battle_object, vars::common::instance::HOLD_REPEAT) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_ARMSPIN_FLAG_PUSH_B_RELEASE);
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        correct_hook,
        set_correct_hook,
        init_settings_hook,
        change_status_request_from_script_hook,
        change_status_request_hook,
        set_status_kind_interrupt_hook,
        can_entry_cliff_hook,
        change_kinetic_hook,
        situation_kind_replace
    );
    skyline::install_hooks!(
        is_enable_transition_term_hook,
        enable_transition_term_hook
    );
    skyline::install_hooks!(update_control, check_button_trigger_hook);
}
