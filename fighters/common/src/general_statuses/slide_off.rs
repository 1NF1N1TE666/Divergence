// claude code: slippery edges. every grounded move can slide off an edge: attacks, throws and grab holds keep going in the air,
// specials restart as their aerial version, and a moveset's own statuses fall. the hooks that call in here are in
// function_hooks/lua_bind_hook.rs
use super::*;

// true for the ground statuses that slip off edges instead of stopping
pub unsafe fn is_edge_slip_status(boma: &mut BattleObjectModuleAccessor) -> bool {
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
pub unsafe fn slide_off_correct_kind(boma: &mut BattleObjectModuleAccessor, kind: i32) -> i32 {
    // true for the ground correction kinds that stop at edges
    if (kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP || kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK) && !is_command_grab_holding(boma) {
        *GROUND_CORRECT_KIND_GROUND
    } else {
        kind
    }
}

// claude code: remembers, per status, that it asked to stop at edges (so it can slide off), and forgets
// it when the status switches to air correction itself (a move that really takes off). see
// slide_off_own_status (below), which gives such a status air physics once it's off the edge
pub unsafe fn note_edge_stop(boma: &mut BattleObjectModuleAccessor, kind: i32) {
    if !boma.is_fighter() || !VarModule::has_var_module(boma.object()) {
        return;
    }
    // true for the ground correction kinds that stop at edges
    if kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP || kind == *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK {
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
    if !boma.is_fighter() || is_slide_off_kind(boma.status()) || boma.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY) {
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
// plays out, while the fighter really falls. a flying throw isn't told: R.O.B.'s up throw ends its dive as soon as it reads ground
pub unsafe fn is_slide_off_air(boma: &mut BattleObjectModuleAccessor) -> bool {
    if !boma.is_fighter() {
        return false;
    }
    let status_kind = boma.status();
    (VarModule::is_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR) && is_slide_off_kind(status_kind) && !is_flying_throw(boma))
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

// gravity and fall speed cap for a move that slid off. a plunge (motion_plunge) raises the cap to its own speed
unsafe fn slide_off_air_physics(boma: &mut BattleObjectModuleAccessor, speed_y: f32) {
    let plunge = VarModule::get_float(boma.object(), vars::common::status::PLUNGE_SPEED);
    let fall_speed = boma.get_param_float("air_speed_y_stable", "").max(plunge);
    function_hooks::air_physics(boma, speed_y, fall_speed);
}

// a throw's motion rate, for the opponent it holds too
unsafe fn set_throw_rate(fighter: &mut L2CFighterCommon, rate: f32) {
    MotionModule::set_rate(fighter.module_accessor, rate);
    LinkModule::send_event_nodes_throw(fighter.module_accessor, Hash40::new("throw_sync_motion"), Hash40::new("invalid"), true, 0, 0, 0);
}

// a plunge dropped this frame: its effect and sound scripts sleep until motion_plunge wakes them
unsafe fn note_drop(fighter: &mut L2CFighterCommon) {
    VarModule::set_float(fighter.battle_object, vars::common::status::PLUNGE_DROP_FRAME, MotionModule::frame(fighter.module_accessor));
    VarModule::on_flag(fighter.battle_object, vars::common::instance::PLUNGE_EFFECT_SLEEP);
    MotionAnimcmdModule::set_sleep_effect(fighter.module_accessor, true);
    MotionAnimcmdModule::set_sleep_sound(fighter.module_accessor, true);
}

// the throws whose animation really moves the fighter up and down: the THROW_KIRBY ones, and R.O.B.'s up throw, a plain THROW
unsafe fn is_flying_throw(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY)
    || (boma.kind() == *FIGHTER_KIND_ROBOT && boma.is_status(*FIGHTER_STATUS_KIND_THROW) && boma.is_motion(Hash40::new("throw_hi")))
}

// the flying throws (is_flying_throw: Kirby, Meta Knight, Charizard, R.O.B. and K. Rool) really move the fighter, so vanilla
// already dives them. it stops dead at the height the throw left from, floor or not: with no floor there, the dive goes on
// with the pose held, opponent and all, and the throw finishes on touching down. it finishes on air physics, like vanilla's
// (START_AIR), so a throw that leaps back up at the end still can.
// hdr: based on HDR's Kirby throws (fighters/kirby/src/status/mod.rs, throw_kirby_map_correction)
pub unsafe extern "C" fn flying_throw_plunge(fighter: &mut L2CFighterCommon) {
    if !is_flying_throw(fighter.boma()) {
        return;
    }
    let is_kirby = fighter.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY);
    let object = fighter.battle_object;
    let pos_y = PostureModule::pos_y(fighter.module_accessor);
    let drop = VarModule::get_float(object, vars::common::status::PLUNGE_HIP_Y) - pos_y;
    VarModule::set_float(object, vars::common::status::PLUNGE_HIP_Y, pos_y);
    if MotionModule::frame(fighter.module_accessor) < 2.0 {
        VarModule::set_float(object, vars::common::instance::PLUNGE_HIP_START, pos_y);
        return;
    }
    let is_touch = GroundModule::is_touch(fighter.module_accessor, *GROUND_TOUCH_FLAG_DOWN as u32);
    let held_rate = VarModule::get_float(object, vars::common::status::PLUNGE_RATE);
    if held_rate != 0.0 {
        if is_touch {
            VarModule::set_float(object, vars::common::status::PLUNGE_RATE, 0.0);
            VarModule::set_float(object, vars::common::status::PLUNGE_SPEED, 0.0);
            VarModule::set_float(object, vars::common::instance::PLUNGE_HIP_START, pos_y);
            if is_kirby {
                fighter.on_flag(*FIGHTER_STATUS_THROW_FLAG_START_AIR);
            } else {
                GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
                KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
            }
            set_throw_rate(fighter, held_rate);
        }
        return;
    }
    if is_touch || !fighter.is_situation(*SITUATION_KIND_AIR) {
        return;
    }
    let air_speed_y_stable = fighter.boma().get_param_float("air_speed_y_stable", "");
    let mut plunge = VarModule::get_float(object, vars::common::status::PLUNGE_SPEED);
    if drop > air_speed_y_stable.max(plunge) {
        plunge = drop.min(PLUNGE_SPEED_MAX);
        VarModule::set_float(object, vars::common::status::PLUNGE_SPEED, plunge);
    }
    let rate = MotionModule::rate(fighter.module_accessor);
    let start_y = VarModule::get_float(object, vars::common::instance::PLUNGE_HIP_START);
    // on air physics the touch flag can miss a floor the throw is standing on, so the floor is looked for as well, all the way
    // down to where the throw left from
    let is_floor_below = GroundModule::ray_check(
        fighter.module_accessor,
        &Vector2f{ x: PostureModule::pos_x(fighter.module_accessor), y: pos_y + 2.0 },
        &Vector2f{ x: 0.0, y: -4.0 - (pos_y - start_y).max(0.0) },
        true
    ) == 1;
    if plunge == 0.0 || rate == 0.0 || is_floor_below {
        return;
    }
    // with no floor to dive to, the impact effects wait for one (motion_plunge wakes them)
    if drop > 0.0 {
        note_drop(fighter);
    }
    if pos_y <= start_y + 1.0 {
        VarModule::set_float(object, vars::common::status::PLUNGE_RATE, rate);
        if is_kirby {
            KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_FALL);
        }
        function_hooks::air_physics(fighter.boma(), -plunge, plunge);
        // the motion is on its landing pose by now, so it goes back a frame, to the dive
        MotionModule::set_frame(fighter.module_accessor, (MotionModule::frame(fighter.module_accessor) - rate).max(0.0), true);
        set_throw_rate(fighter, 0.0);
    }
}

// claude code: a motion's own drop carries a move that slid off. most jumping ground moves only raise the hip bone, not the
// fighter's position, so the hip is measured against "top" every frame. once a move has risen, a hip drop faster than the
// fall speed becomes the fall speed. a plunging attack then holds its pose and the hitbox stays with it until it touches down.
// a plunging throw holds the same way, opponent and all, but only if it drops faster than a fast fall: K. Rool's forward
// throw just bobs the hip, a little faster than he falls
// HDR does this by hand per fighter (krool/gaogaen/trail status/attack_lw4.rs), at -12 for the two heavies
const PLUNGE_RISE_MIN: f32 = 3.0;
const PLUNGE_HIT_WAIT: f32 = 3.0;
const PLUNGE_LANDED_HEIGHT: f32 = 2.0;
const PLUNGE_SPEED_MAX: f32 = 12.0;
pub unsafe extern "C" fn motion_plunge(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    // the effect and sound scripts a plunge put to sleep wake once the pose is let go, the move is over, or no hitbox came with the drop
    if VarModule::is_flag(object, vars::common::instance::PLUNGE_EFFECT_SLEEP)
    && VarModule::get_float(object, vars::common::status::PLUNGE_RATE) == 0.0
    && (VarModule::get_float(object, vars::common::status::PLUNGE_SPEED) == 0.0
        || MotionModule::frame(fighter.module_accessor) > VarModule::get_float(object, vars::common::status::PLUNGE_DROP_FRAME) + PLUNGE_HIT_WAIT) {
        VarModule::off_flag(object, vars::common::instance::PLUNGE_EFFECT_SLEEP);
        MotionAnimcmdModule::set_sleep_effect(fighter.module_accessor, false);
        MotionAnimcmdModule::set_sleep_sound(fighter.module_accessor, false);
    }
    let status_kind = fighter.status();
    if is_flying_throw(fighter.boma())
    || (!is_slide_off_kind(status_kind) && !VarModule::is_flag(object, vars::common::status::EDGE_STOP_SLIPPED)) {
        return;
    }
    let hip_y = joint_pos(fighter.module_accessor, Hash40::new("hip"), true).y - joint_pos(fighter.module_accessor, Hash40::new("top"), true).y;
    let is_throw = status_kind == *FIGHTER_STATUS_KIND_THROW;
    let last_hip_y = VarModule::get_float(object, vars::common::status::PLUNGE_HIP_Y);
    let start = VarModule::get_float(object, vars::common::instance::PLUNGE_HIP_START);
    VarModule::set_float(object, vars::common::status::PLUNGE_HIP_Y, hip_y);
    // a smash's swing carries on the motion its startup began in the air, so it keeps the startup's height
    let is_smash_swing = fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_LW4]);
    if start == 0.0 || (MotionModule::frame(fighter.module_accessor) < 2.0 && !is_smash_swing) {
        VarModule::set_float(object, vars::common::instance::PLUNGE_HIP_START, hip_y);
        VarModule::set_float(object, vars::common::instance::PLUNGE_HIP_PEAK, hip_y);
        return;
    }
    let peak = VarModule::get_float(object, vars::common::instance::PLUNGE_HIP_PEAK).max(hip_y);
    VarModule::set_float(object, vars::common::instance::PLUNGE_HIP_PEAK, peak);
    if !VarModule::is_flag(object, vars::common::instance::SLIDE_OFF_AIR)
    && !VarModule::is_flag(object, vars::common::status::SLID_OFF_OWN_STATUS) {
        return;
    }
    let plunge = VarModule::get_float(object, vars::common::status::PLUNGE_SPEED);
    let held_rate = VarModule::get_float(object, vars::common::status::PLUNGE_RATE);
    let held_frames = VarModule::get_float(object, vars::common::status::PLUNGE_HELD_FRAMES);
    // what a plunge holds for: an attack's hitbox, or the opponent a throw still has
    let is_hitting = if is_throw {
        LinkModule::get_node_object_id(fighter.module_accessor, *LINK_NO_CAPTURE) as u32 != *BATTLE_OBJECT_ID_INVALID as u32
    } else {
        (0..8).any(|id| AttackModule::is_attack(fighter.module_accessor, id, false))
    };
    if held_rate != 0.0 {
        // a slam held on its drop lets go again if no hitbox came out with it, and a throw if it lost its opponent
        if (held_frames == 1.0 || is_throw) && !is_hitting {
            VarModule::set_float(object, vars::common::status::PLUNGE_RATE, 0.0);
            VarModule::set_float(object, vars::common::status::PLUNGE_HELD_FRAMES, 0.0);
            MotionModule::set_rate(fighter.module_accessor, held_rate);
            return;
        }
        if !StopModule::is_stop(fighter.module_accessor) {
            VarModule::set_float(object, vars::common::status::PLUNGE_HELD_FRAMES, held_frames + 1.0);
        }
        return;
    }
    let drop = last_hip_y - hip_y;
    let air_speed_y_stable = fighter.boma().get_param_float("air_speed_y_stable", "");
    let is_drop = drop > air_speed_y_stable.max(plunge) && (plunge != 0.0 || peak - start >= PLUNGE_RISE_MIN);
    let plunge = if is_drop { drop.min(PLUNGE_SPEED_MAX) } else { plunge };
    if is_drop {
        VarModule::set_float(object, vars::common::status::PLUNGE_SPEED, plunge);
    }
    // grab holds never hold the pose, nor do throws that drop no faster than a fast fall. a throw plays slower on a heavy
    // opponent, so its drop is judged at full speed
    let rate = MotionModule::rate(fighter.module_accessor);
    if plunge == 0.0
    || held_frames != 0.0
    || rate == 0.0
    || !is_slide_off_kind(status_kind)
    || is_hold_kind(status_kind)
    || (is_throw && (!is_hitting || plunge <= fighter.boma().get_param_float("dive_speed_y", "") * rate)) {
        return;
    }
    // an impact effect often shares its frame with the hitbox, so the effect script sleeps from the drop on and waits for the floor
    if is_drop {
        note_drop(fighter);
    }
    // the pose holds once another frame of its drop would reach the floor, so later script lines wait for the floor. an attack's
    // also holds higher up, once its hitbox is out and the drop stops speeding up, but not for a hitbox long after the drop
    let is_near_floor = hip_y - start <= drop.clamp(0.0, PLUNGE_SPEED_MAX);
    let is_ready = if is_throw {
        is_near_floor
    } else {
        MotionModule::frame(fighter.module_accessor) <= VarModule::get_float(object, vars::common::status::PLUNGE_DROP_FRAME) + PLUNGE_HIT_WAIT
            && if is_drop { is_near_floor } else { is_hitting }
    };
    if is_ready {
        VarModule::set_float(object, vars::common::status::PLUNGE_RATE, rate);
        VarModule::set_float(object, vars::common::status::PLUNGE_HELD_FRAMES, 1.0);
        // a throw's drop often ends in the frame that shows it, on the landing pose: it goes back a frame, to the dive
        if is_throw && hip_y - start <= PLUNGE_LANDED_HEIGHT {
            MotionModule::set_frame(fighter.module_accessor, (MotionModule::frame(fighter.module_accessor) - rate).max(0.0), true);
        }
        if is_throw {
            set_throw_rate(fighter, 0.0);
        } else {
            MotionModule::set_rate(fighter.module_accessor, 0.0);
        }
    }
}

// claude code: keeps a slid-off move falling when it moves on to its next status (like a jab
// restarting), which resets ground correction and gravity, caps the fall at the fighter's fall
// speed (or its plunge's), and remembers it for the next status
pub unsafe fn keep_slide_off_air(boma: &mut BattleObjectModuleAccessor) {
    hold_thrown_opponent(boma);
    let plunge = VarModule::get_float(boma.object(), vars::common::status::PLUNGE_SPEED);
    if plunge != 0.0
    || GroundModule::get_correct(boma) != *GROUND_CORRECT_KIND_AIR
    || !KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) {
        let speed_y = VarModule::get_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y);
        slide_off_air_physics(boma, speed_y.min(-plunge));
    }
    let gravity = boma.get_gravity_energy() as *mut smash::app::FighterKineticEnergyGravity;
    let fall_speed = boma.get_param_float("air_speed_y_stable", "").max(plunge);
    let speed_y = lua_bind::KineticEnergy::get_speed_y(gravity as *mut smash::app::KineticEnergy);
    if speed_y < -fall_speed {
        lua_bind::FighterKineticEnergyGravity::set_speed(gravity, -fall_speed);
    }
    VarModule::set_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y, speed_y.max(-fall_speed));
}

// claude code: a slid-off move's scripts read the situation from the global table too, so it says
// ground there as well (is_slide_off_air)
pub unsafe fn slide_off_ground_globals(fighter: &mut L2CFighterCommon) {
    if is_slide_off_air(fighter.boma()) {
        fighter.global_table[globals::SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
        fighter.global_table[globals::PREV_SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
    }
}

// claude code: runs a slid-off move in the air. attacks end in a fall
// once they can be cancelled, throws play out. touching down, attacks land, and throws and held plunges carry on grounded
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
        VarModule::set_float(fighter.battle_object, vars::common::status::PLUNGE_SPEED, 0.0);
        let plunge_rate = VarModule::get_float(fighter.battle_object, vars::common::status::PLUNGE_RATE);
        if plunge_rate != 0.0 {
            // the slam finishes on the floor
            VarModule::set_float(fighter.battle_object, vars::common::status::PLUNGE_RATE, 0.0);
            if is_throw {
                set_throw_rate(fighter, plunge_rate);
            } else {
                MotionModule::set_rate(fighter.module_accessor, plunge_rate);
                StatusModule::set_situation_kind(fighter.module_accessor, smash::app::SituationKind(*SITUATION_KIND_GROUND), false);
            }
        }
        if is_throw || plunge_rate != 0.0 {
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
    // a flying throw's own motion carries it until its dive holds
    if is_flying_throw(fighter.boma()) && VarModule::get_float(fighter.battle_object, vars::common::status::PLUNGE_RATE) == 0.0 {
        hold_thrown_opponent(fighter.boma());
        KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        return;
    }
    keep_slide_off_air(fighter.boma());
}

// claude code: slide-off physics for statuses slide_off_air doesn't know: a slotted moveset's own
// statuses (and vanilla specials) slide off edges too, but never ask for FALL, so they would drift on at
// ground height. a status that asked to stop at edges (EDGE_STOP_SLIPPED) and is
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
    || (!started && !VarModule::is_flag(object, vars::common::status::EDGE_STOP_SLIPPED)) {
        return;
    }
    if !started {
        // a grab hold that slid off without asking for a status keeps hold and falls, like a throw
        let status_kind = fighter.status();
        if is_hold_kind(status_kind)
        && fighter.is_situation(*SITUATION_KIND_AIR)
        && GroundModule::get_correct(fighter.module_accessor) != *GROUND_CORRECT_KIND_AIR {
            // a move that just slid off starts falling from a standstill
            let boma = fighter.boma();
            VarModule::on_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR);
            VarModule::set_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y, 0.0);
            slide_off_air_physics(boma, 0.0);
            hold_thrown_opponent(boma);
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
        slide_off_air_physics(fighter.boma(), 0.0);
        return;
    }
    if GroundModule::is_touch(fighter.module_accessor, *GROUND_TOUCH_FLAG_DOWN as u32) {
        VarModule::off_flag(object, vars::common::status::SLID_OFF_OWN_STATUS);
        VarModule::set_float(object, vars::common::status::PLUNGE_SPEED, 0.0);
        GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
        KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        return;
    }
    keep_slide_off_air(fighter.boma());
}

// claude code: status requests around sliding off. a move that just slid off asks for FALL: ground
// moves keep going, specials restart as their aerial version
// (special_restart), anything else falls. while one runs, its own next statuses go through,
// standing/moving/landing ones become FALL, and anything else (getting hit, a special) just ends it.
// Err = no say
pub unsafe fn slide_off_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Result<Option<i32>, ()> {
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
    && special_lock::special_used_flag(status_kind).is_none()
    && (status_kind >= *FIGHTER_STATUS_KIND_SPECIAL_N
        || status_kind == *FIGHTER_STATUS_KIND_FALL
        || status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL) {
        if let Some(last) = special_restart(boma) {
            return Ok(function_hooks::lua_bind_hook::filter_status_request(boma, last));
        }
    }
    // a flying throw off the ground before its leap asks for FALL, which lets go of the opponent: it leaps from the air instead
    if boma.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY)
    && status_kind == *FIGHTER_STATUS_KIND_FALL
    && boma.is_situation(*SITUATION_KIND_AIR)
    && WorkModule::is_enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_THROW_KIRBY_GROUND)
    && !CancelModule::is_enable_cancel(boma)
    && !MotionModule::is_end(boma) {
        boma.on_flag(*FIGHTER_STATUS_THROW_FLAG_START_AIR);
        return Ok(None);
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
        // a move that just slid off starts falling from a standstill
        VarModule::on_flag(boma.object(), vars::common::instance::SLIDE_OFF_AIR);
        VarModule::set_float(boma.object(), vars::common::instance::SLIDE_OFF_SPEED_Y, 0.0);
        slide_off_air_physics(boma, 0.0);
        hold_thrown_opponent(boma);
        return Ok(None);
    }
    Err(())
}

// claude code: the special to restart as its aerial version after sliding off, if any. it has to have
// started on the ground (IN_SPECIAL)
unsafe fn special_restart(boma: &mut BattleObjectModuleAccessor) -> Option<i32> {
    if !VarModule::is_flag(boma.object(), vars::common::instance::IN_SPECIAL)
    || boma.status() < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return None;
    }
    let last = VarModule::get_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND);
    // whether a special that slid off may restart as its aerial version. it has to still be in
    // its opening status: the generic one, or the own status it split into on its first frame (Bowser's
    // SPECIAL_HI_G). an ending status (Falcon's SPECIAL_S_END, SPECIAL_LW_END) would start the whole move
    // over, so it falls. one that's finished or cancellable is ending too
    let split = VarModule::get_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND);
    let restarts_in_air = special_lock::special_used_flag(last).is_some()
    && (boma.is_status(last) || (split != 0 && boma.is_status(split)))
    && !MotionModule::is_end(boma)
    && !CancelModule::is_enable_cancel(boma);
    if !restarts_in_air {
        return None;
    }
    Some(last)
}

