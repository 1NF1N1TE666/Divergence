#![allow(improper_ctypes_definitions)]
// grabs, throws and tethers

// claude code: grabs without mashing or pummels. a grab holds for 60 frames (common `capture_cut_frame`). the attacker can
// throw at any time in it, and its end is a throw instead of a release. the attacker always gets the throw they input, or the one
// toward the nearest blast zone without one. an opponent holding that direction as the throw starts can't be grabbed again until
// their hitstun ends: the damage statuses start the immunity, and the game counts it down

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

// the fighter this one holds, if any
pub unsafe fn held_opponent(boma: *mut BattleObjectModuleAccessor) -> Option<*mut BattleObjectModuleAccessor> {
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
    // the opponent's guess, as the attacker's throw. a held stick first, as the game's throw commands only come from a fresh tilt.
    // then the command still in the buffer, by the opponent's own facing, so forward and back swap when they face the attacker
    let guess = 'guess_input: {
        let opponent: &mut BattleObjectModuleAccessor = &mut *opponent;
        let attacker_lr: f32 = boma.lr();
        // the direction a fighter tilts either stick in, as the attacker's throw
        let left = (opponent.left_stick_x(), opponent.left_stick_y());
        let right = (opponent.right_stick_x(), opponent.right_stick_y());
        let (x, y) = if left.0.abs().max(left.1.abs()) >= VarModule::get_float(boma.object(), vars::common::tuning::GUESS_STICK) { left } else { right };
        let x = x * attacker_lr;
        let held = if x.abs().max(y.abs()) < VarModule::get_float(boma.object(), vars::common::tuning::GUESS_STICK) {
            0
        } else if y.abs() > x.abs() {
            if y > 0.0 { THROW_HI } else { THROW_LW }
        } else if x > 0.0 {
            THROW_F
        } else {
            THROW_B
        };
        if held != 0 {
            break 'guess_input held;
        }
        let is_facing = opponent.lr() != attacker_lr;
        match throw_input(opponent) {
            THROW_F if is_facing => THROW_B,
            THROW_B if is_facing => THROW_F,
            input => input
        }
    };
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
    if boma.status_frame() < VarModule::get_int(fighter.battle_object, vars::common::tuning::GUESS_FRAMES) && (status == *FIGHTER_STATUS_KIND_THROW || throw_statuses(boma).contains(&status)) {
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

// claude code: slam throws. a throw whose effect script draws the ground slam ring as it lets go spikes the foe at its own
// angle mirrored downward. a floor bounce mirrors it back up (damage.rs). off the ground the ring itself isn't drawn: there's
// nothing there to slam them against. a thrower landing from a leap draws the same ring, with the foe held up off the floor

// how far the foe's hip is over the thrower's
unsafe fn hip_gap(thrower: *mut BattleObjectModuleAccessor, foe: *mut BattleObjectModuleAccessor) -> f32 {
    joint_pos(foe, Hash40::new("hip"), true).y - joint_pos(thrower, Hash40::new("hip"), true).y
}

// the touch flag and the situation can both be wrong on a throw in the air (slide_off.rs), so the floor is looked for
unsafe fn is_over_floor(boma: *mut BattleObjectModuleAccessor) -> bool {
    let start = Vector2f{ x: PostureModule::pos_x(boma), y: PostureModule::pos_y(boma) + 2.0 };
    ray_hit(boma, &start, &Vector2f{ x: 0.0, y: -4.0 }).is_some()
}

// true for a throw with no floor under it: its sounds of someone hitting the floor aren't played
unsafe fn is_air_throw(lua_state: u64) -> bool {
    let boma = &mut *sv_system::battle_object_module_accessor(lua_state);
    boma.is_fighter()
    && boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_THROW_KIRBY])
    && !is_over_floor(boma)
}

// notes the motion frame a throw draws a slam ring on. false = a ring in midair, not to be drawn
unsafe fn note_ring(lua_state: u64) -> bool {
    let boma = &mut *sv_system::battle_object_module_accessor(lua_state);
    if !boma.is_fighter() || !boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_THROW_KIRBY]) {
        return true;
    }
    let effect = L2CAgent::new(lua_state).pop_lua_stack(1).get_hash().hash;
    if effect != smash::hash40("sys_crown") && effect != smash::hash40("sys_quake") {
        return true;
    }
    VarModule::set_float(boma.object(), vars::common::status::THROW_RING_FRAME, MotionModule::frame(boma) + 1.0);
    // a foe already let go of is measured as the throw hits (slam_meteor)
    let foe_id = LinkModule::get_node_object_id(boma, *LINK_NO_CAPTURE) as u32;
    let gap = if foe_id != *BATTLE_OBJECT_ID_INVALID as u32 && sv_battle_object::is_active(foe_id) {
        hip_gap(boma, sv_battle_object::module_accessor(foe_id))
    } else {
        f32::MAX
    };
    VarModule::set_float(boma.object(), vars::common::status::THROW_RING_GAP, gap);
    is_over_floor(boma)
}

// the three effect commands throws draw the ring with
#[skyline::hook(replace = smash::app::sv_animcmd::EFFECT)]
unsafe fn effect_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::LANDING_EFFECT)]
unsafe fn landing_effect_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::LANDING_EFFECT_FLIP)]
unsafe fn landing_effect_flip_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

// the knockdown and landing sounds, and the knockdown ones some throws play as plain sounds
#[skyline::hook(replace = smash::app::sv_animcmd::PLAY_DOWN_SE)]
unsafe fn play_down_se(lua_state: u64) {
    if !is_air_throw(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::PLAY_LANDING_SE)]
unsafe fn play_landing_se(lua_state: u64) {
    if !is_air_throw(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::PLAY_SE)]
unsafe fn play_se(lua_state: u64) {
    const FLOOR_SOUNDS: [u64; 5] = [
        smash::hash40("se_common_down_s_01"),
        smash::hash40("se_common_down_m_01"),
        smash::hash40("se_common_down_l_01"),
        smash::hash40("se_common_down_soil_s"),
        smash::hash40("se_krool_landing03")
    ];
    let sound = L2CAgent::new(lua_state).pop_lua_stack(1).get_hash().hash;
    if !FLOOR_SOUNDS.contains(&sound) || !is_air_throw(lua_state) {
        original!()(lua_state);
    }
}

// a hit landed on `foe` (modes/on_hit.rs crit_damage_hook, before its knockback is worked out): a slam throw's angle is mirrored
// downward, in the attack module's own data, which the knockback is read from
pub unsafe fn slam_meteor(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) {
    end_offstage_meteor(foe);
    if !is_abs || foe.is_null() || !sv_battle_object::is_active(attacker_id) {
        return;
    }
    let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
    if !attacker.is_fighter() {
        return;
    }
    let ring = VarModule::get_float(attacker.object(), vars::common::status::THROW_RING_FRAME);
    let gap = VarModule::get_float(attacker.object(), vars::common::status::THROW_RING_GAP);
    let data = AttackModule::attack_data(attacker, id, is_abs) as *mut smash_rs::app::AttackData;
    if data.is_null() {
        return;
    }
    // the Sakurai angle launches at 38
    let angle = if (*data).vector == 361 { 38 } else { (*data).vector };
    let is_slam = ring != 0.0
        && (0.0..=VarModule::get_float(attacker.object(), vars::common::tuning::RING_FRAMES)).contains(&(MotionModule::frame(attacker) + 1.0 - ring))
        && gap.min(hip_gap(attacker, foe)) <= VarModule::get_float(attacker.object(), vars::common::tuning::SLAM_HIP_GAP);
    if is_slam && (1..180).contains(&angle) {
        (*data).vector = 360 - angle;
    }
    // a throw that sends them down with no floor anywhere under them is weaker
    let hip = joint_pos(foe, Hash40::new("hip"), true);
    if id == *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW
    && (*foe).is_fighter()
    && (181..360).contains(&(*data).vector)
    && ray_hit(foe, &Vector2f{ x: hip.x, y: hip.y }, &Vector2f{ x: 0.0, y: -1000.0 }).is_none() {
        DamageModule::set_reaction_mul(foe, 1.0 / VarModule::get_float(attacker.object(), vars::common::tuning::OFFSTAGE_METEOR_DIV));
        VarModule::on_flag((*foe).object(), vars::common::instance::OFFSTAGE_METEOR);
    }
}

// puts an offstage meteor throw's knockback multiplier back to normal
unsafe fn end_offstage_meteor(foe: *mut BattleObjectModuleAccessor) {
    if !foe.is_null() && (*foe).is_fighter() && VarModule::is_flag((*foe).object(), vars::common::instance::OFFSTAGE_METEOR) {
        VarModule::off_flag((*foe).object(), vars::common::instance::OFFSTAGE_METEOR);
        DamageModule::set_reaction_mul(foe, 1.0);
    }
}

// every frame: it ends with the hitstun. a new hit ends it too (slam_meteor)
pub unsafe extern "C" fn offstage_meteor_reset(fighter: &mut L2CFighterCommon) {
    let status = fighter.status();
    if !StopModule::is_stop(fighter.module_accessor)
    && !StatusModule::is_changing(fighter.module_accessor)
    && status != *FIGHTER_STATUS_KIND_THROWN
    && !damage::hit_statuses().contains(&status)
    && !damage::is_bounce_status(status) {
        end_offstage_meteor(fighter.module_accessor);
    }
}

// claude code: tether wall latch. there are no ledges, so a tether grabs walls instead, the way Byleth's
// Sword of the Creator does: it latches on, reels the fighter in and wall jumps. the pieces:
// - who and how far: HDR's list of tether zairs (fighters/common/src/function_hooks/lua_bind_hook/ground.rs,
//   tether_zair) and the reach of their ledge boxes, from Dionysus' tether table (dionysus_core/src/tether.rs)
// - the tether itself: the game's own AIR_LASSO statuses, each fighter's own called through the original,
//   named and ordered like Dionysus' fighter template (custom_fighters/template_v2/src/tether.rs). they look
//   for a ledge, so while latched the ledge checks answer with the wall
// - the angle and lining up with the wall: Byleth's (param_special_hi, SPECIAL_HI_WALL_JUMP)
// zairs, the tether specials and the Belmonts' whip aerials

use super::*;
use smash_rs::cpp::simd::Vector4;

// how far a tether looks for a wall, from its ledge box (cliff_hang_data in the fighter's vl.prc): forward,
// up and down from where it aims. forward < 0 looks behind (Belmont back airs)
struct Reach {
    forward: f32,
    up: f32,
    down: f32,
    from_shoulder: bool // zairs aim from the shoulder; the rest from the fighter's position, like their ledge box
}

const fn reach_box(forward: f32, up: f32, down: f32) -> Option<Reach> {
    Some(Reach { forward, up, down, from_shoulder: false })
}

const fn zair_box(forward: f32, up: f32, down: f32) -> Option<Reach> {
    Some(Reach { forward, up, down, from_shoulder: true })
}

// the tethers in their ledge search window: zairs (AIR_LASSO), the tether specials and the Belmonts' whip
// aerials, the moves HDR lists in can_entry_cliff (tether_zair, tether_special, tether_aerial). Byleth's up
// special grabs walls already
unsafe fn reach(boma: &mut BattleObjectModuleAccessor) -> Option<Reach> {
    let kind = boma.kind();
    let status = boma.status();
    if [*FIGHTER_KIND_SIMON, *FIGHTER_KIND_RICHTER].contains(&kind) {
        if status != *FIGHTER_STATUS_KIND_ATTACK_AIR
        || !boma.is_flag(*FIGHTER_SIMON_INSTANCE_WORK_ID_FLAG_ATTACK_AIR_LASSO_FLAG_CHECK) {
            return None;
        }
        // the box their AttackAir main loop picks for each whip motion (FIGHTER_SIMON_CLIFF_HANG_DATA_AIR_LASSO_*)
        return match MotionModule::motion_kind(boma) {
            0xc3495ada5 => reach_box(70.0, 40.0, -20.0), // F
            0xfdbf74a7b => reach_box(70.0, 30.0, -40.0), // F_LW
            0xfcaf6254b => reach_box(-70.0, 58.0, -15.0), // B_HI
            0xc33f869bc => reach_box(-70.0, 40.0, -20.0), // B
            0xf5495dd2c => reach_box(-70.0, 30.0, -40.0), // B_LW
            0xdde67d935 => reach_box(35.0, 70.0, 18.0), // HI
            _ => reach_box(70.0, 58.0, -15.0) // F_HI
        };
    }
    if !boma.is_flag(*FIGHTER_STATUS_AIR_LASSO_FLAG_CHECK) {
        return None;
    }
    if status == *FIGHTER_STATUS_KIND_AIR_LASSO {
        return if [*FIGHTER_KIND_SAMUS, *FIGHTER_KIND_SAMUSD].contains(&kind) {
            zair_box(57.0, 44.0, -34.0)
        } else if kind == *FIGHTER_KIND_SZEROSUIT {
            zair_box(60.0, 40.0, -10.0)
        } else if [*FIGHTER_KIND_YOUNGLINK, *FIGHTER_KIND_TOONLINK, *FIGHTER_KIND_LUCAS].contains(&kind) {
            zair_box(60.0, 48.0, -34.0)
        } else {
            None
        };
    }
    // the specials' AIR_LASSO boxes (cliff_hang_data index 1)
    if kind == *FIGHTER_KIND_SZEROSUIT && status == *FIGHTER_STATUS_KIND_SPECIAL_S {
        reach_box(60.0, 40.0, -10.0)
    } else if kind == *FIGHTER_KIND_SHIZUE && status == *FIGHTER_STATUS_KIND_SPECIAL_S {
        reach_box(60.0, 55.0, -25.0)
    } else if kind == *FIGHTER_KIND_JACK && status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        reach_box(62.0, 70.0, -25.0)
    } else if kind == *FIGHTER_KIND_PFUSHIGISOU && status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        reach_box(72.0, 65.0, -52.0)
    } else if kind == *FIGHTER_KIND_TANTAN && status == *FIGHTER_TANTAN_STATUS_KIND_SPECIAL_HI_AIR {
        reach_box(67.0, 70.0, -25.0)
    } else {
        None
    }
}

// true while a tether is latched onto a wall
pub unsafe fn is_latched(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && VarModule::is_flag(boma.object(), vars::common::instance::TETHER_WALL)
}

// the wall spot, kept where the ledge checks can point to it: one per player
unsafe fn wall_pos(boma: &mut BattleObjectModuleAccessor) -> *const [f32; 4] {
    static mut WALL_POS: [[f32; 4]; 8] = [[0.0; 4]; 8];
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize;
    WALL_POS[entry] = [
        VarModule::get_float(boma.object(), vars::common::instance::TETHER_WALL_X),
        VarModule::get_float(boma.object(), vars::common::instance::TETHER_WALL_Y),
        PostureModule::pos_z(boma),
        0.0
    ];
    &WALL_POS[entry]
}

// where a ray meets a wall that faces it and is at most WALL_ANGLE_MAX off upright. wall jumps look with it too
// (air::face_wall)
pub unsafe fn wall_hit(boma: *mut BattleObjectModuleAccessor, start: &Vector2f, ray: &Vector2f) -> Option<Vector2f> {
    let (pos, normal) = ray_hit(boma, start, ray)?;
    let is_wall = normal.x * ray.x < 0.0
        && normal.y.atan2(normal.x.abs()).to_degrees().abs() < VarModule::get_float((*boma).object(), vars::common::tuning::WALL_ANGLE_MAX);
    if is_wall { Some(pos) } else { None }
}

// looks for a wall within reach: level first (or the box's height nearest level), then up and down to the
// corners of the ledge box. gives the spot and the side it's on (1 = right)
unsafe fn find_wall(boma: &mut BattleObjectModuleAccessor, reach: &Reach) -> Option<(Vector2f, f32)> {
    let side = boma.lr() * reach.forward.signum();
    let scale = PostureModule::scale(boma);
    let start = if reach.from_shoulder {
        let shoulder = joint_pos(boma, Hash40::new("shoulderr"), true);
        Vector2f::new(shoulder.x, shoulder.y)
    } else {
        Vector2f::new(PostureModule::pos_x(boma), PostureModule::pos_y(boma))
    };
    for y in [0.0f32.clamp(reach.down, reach.up), reach.up, reach.down] {
        let ray = Vector2f::new(reach.forward.abs() * side * scale, y * scale);
        if let Some(pos) = wall_hit(boma, &start, &ray) {
            return Some((pos, side));
        }
    }
    None
}

// a tether's own ledge check, asked by its status in the search window (FLAG_CHECK): a wall in reach latches
// on and counts as the ledge, the same frame, so even a one-frame window (Zero Suit Samus' side special,
// Ivysaur's up special) catches it. the status then makes its own rope and goes to the reach, as it would for
// a ledge
unsafe fn try_latch(boma: &mut BattleObjectModuleAccessor) -> bool {
    if is_latched(boma) {
        return true;
    }
    if !boma.is_fighter() || !boma.is_situation(*SITUATION_KIND_AIR) {
        return false;
    }
    let Some(reach) = reach(boma) else { return false };
    let Some((pos, side)) = find_wall(boma, &reach) else { return false };
    VarModule::on_flag(boma.object(), vars::common::instance::TETHER_WALL);
    VarModule::set_float(boma.object(), vars::common::instance::TETHER_WALL_X, pos.x);
    VarModule::set_float(boma.object(), vars::common::instance::TETHER_WALL_Y, pos.y);
    VarModule::set_float(boma.object(), vars::common::instance::TETHER_WALL_LR, side);
    true
}

// a tether status corrects its position to the ledge it's on. on a wall it's plain air correction, like
// Byleth's
unsafe fn air_correct(fighter: &mut L2CFighterCommon) {
    if is_latched(fighter.boma()) {
        GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    }
}

// tether reach main, kept on air correction
unsafe extern "C" fn reach_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_AIR_LASSO_REACH)(fighter);
    air_correct(fighter);
    ret
}

// the hang is skipped on a wall: it reels in right away
unsafe extern "C" fn hang_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_AIR_LASSO_HANG)(fighter);
    air_correct(fighter);
    if is_latched(fighter.boma()) {
        fighter.change_status_req(*FIGHTER_STATUS_KIND_AIR_LASSO_REWIND, false);
    }
    ret
}

// tether rewind main, kept on air correction
unsafe extern "C" fn rewind_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_AIR_LASSO_REWIND)(fighter);
    air_correct(fighter);
    ret
}

// the wall jump out of the reel (air.rs): their middle (rot) on the spot the rope held, then out from it so
// they aren't inside the wall, facing away from it: the wall jump's push is along the way a fighter faces
// (kinetic WALL_JUMP: passive_wall_jump_x_speed * lr)
pub unsafe fn leave_wall(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_latched(boma) {
        return;
    }
    VarModule::off_flag(fighter.battle_object, vars::common::instance::TETHER_WALL);
    let lr = VarModule::get_float(fighter.battle_object, vars::common::instance::TETHER_WALL_LR);
    let wall = *wall_pos(boma);
    let rot = joint_pos(boma, Hash40::new("rot"), true);
    let pos = *PostureModule::pos(boma);
    let out = 4.0 * PostureModule::scale(boma);
    PostureModule::set_pos(boma, &Vector3f::new(pos.x + wall[0] - rot.x - lr * out, pos.y + wall[1] - rot.y, pos.z));
    PostureModule::set_lr(boma, -lr);
    PostureModule::update_rot_y_lr(boma);
}

// a latched tether's statuses check for a ledge the way they always do, and find the wall. a ledge grab the
// reach or hang asks for becomes the reel, and one the reel asks for becomes the wall jump. one asked for
// before the rope is out (by the move that latched) is refused: there's no ledge to grab
pub unsafe fn ledge_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    let status_kind = if !is_latched(boma)
    || ![
        *FIGHTER_STATUS_KIND_CLIFF_CATCH_MOVE,
        *FIGHTER_STATUS_KIND_CLIFF_CATCH,
        *FIGHTER_STATUS_KIND_CLIFF_WAIT
    ].contains(&status_kind) {
        status_kind
    } else if boma.is_status(*FIGHTER_STATUS_KIND_AIR_LASSO_REWIND) {
        *FIGHTER_STATUS_KIND_WALL_JUMP
    } else if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_AIR_LASSO_REACH, *FIGHTER_STATUS_KIND_AIR_LASSO_HANG]) {
        *FIGHTER_STATUS_KIND_AIR_LASSO_REWIND
    } else {
        return None;
    };
    // every status request (requests.rs filter): a latch lets go once the fighter heads anywhere but the
    // tether's own statuses. latches have no limit, unlike standard wall jumps (air.rs)
    if is_latched(boma) && ![
        *FIGHTER_STATUS_KIND_AIR_LASSO_REACH,
        *FIGHTER_STATUS_KIND_AIR_LASSO_HANG,
        *FIGHTER_STATUS_KIND_AIR_LASSO_REWIND,
        *FIGHTER_STATUS_KIND_WALL_JUMP
    ].contains(&status_kind) {
        VarModule::off_flag(boma.object(), vars::common::instance::TETHER_WALL);
    }
    Some(status_kind)
}

// the ledge checks of the tether statuses: in a tether's search window they look for a wall (try_latch), and
// while latched they find it. Joker's and Min Min's up specials (and the Belmonts' up air) ask this one, then
// can_entry_cliff (requests.rs, false for everything else: no ledges)
#[skyline::hook(replace = GroundModule::is_status_cliff)]
unsafe fn divergence_is_status_cliff(boma: &mut BattleObjectModuleAccessor) -> bool {
    try_latch(boma) || original!()(boma)
}

// the common ledge check the rest ask: the zairs (common AirLasso), Zero Suit Samus' and Isabelle's side
// specials, Ivysaur's up special and the Belmonts' whip aerials
#[skyline::hook(replace = L2CFighterCommon_sub_fighter_general_term_is_cliff_check_pos)]
unsafe fn sub_fighter_general_term_is_cliff_check_pos(fighter: &mut L2CFighterCommon) -> L2CValue {
    if try_latch(fighter.boma()) {
        return L2CValue::Bool(true);
    }
    original!()(fighter)
}

// ledge direction for a latched tether: toward the wall
#[skyline::hook(replace = GroundModule::hang_cliff_dir)]
unsafe fn divergence_hang_cliff_dir(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if is_latched(boma) {
        return -VarModule::get_float(boma.object(), vars::common::instance::TETHER_WALL_LR);
    }
    original!()(boma)
}

// ledge position for a latched tether: the wall point
#[skyline::hook(replace = GroundModule::hang_cliff_pos)]
unsafe fn divergence_hang_cliff_pos(boma: &mut BattleObjectModuleAccessor) -> u64 {
    if is_latched(boma) {
        return wall_pos(boma) as u64;
    }
    original!()(boma)
}

// ledge position (3D) for a latched tether: the wall point
#[skyline::hook(replace = GroundModule::hang_cliff_pos_3f)]
unsafe fn divergence_hang_cliff_pos_3f(boma: &mut BattleObjectModuleAccessor) -> Vector4 {
    if is_latched(boma) {
        return Vector4 { vec: *wall_pos(boma) };
    }
    original!()(boma)
}

// Fighter's link event handler (13.0.4 and 13.0.5; each fighter's own ON_LINK_EVENT runs inside it). the rope asks its
// fighter for the spot it hangs from, and tells it when the reel is done: that's the wall jump. the event's
// kind is at 0x10, its answer at 0x28 (answered) and 0x30 (the spot)
#[skyline::hook(offset = 0x635390)]
unsafe fn divergence_on_link_event(fighter: *mut BattleObject, event: *mut u8) -> u64 {
    let boma = &mut *(*fighter).module_accessor;
    if !is_latched(boma) {
        return call_original!(fighter, event);
    }
    let kind = *(event.add(0x10) as *const u64) & 0xFF_FFFF_FFFF;
    if kind == hash40("weapon_lasso_hang_rewind_end") {
        StatusModule::change_status_request(boma, *FIGHTER_STATUS_KIND_WALL_JUMP, false);
        return 0;
    }
    let ret = call_original!(fighter, event);
    if kind == hash40("weapon_lasso_cliff_pos") {
        *event.add(0x28) = 1;
        *(event.add(0x30) as *mut [f32; 4]) = *wall_pos(boma);
    }
    ret
}

// claude code: the backstop. no ledges, so a fighter never starts a ledge status, whatever path asked for it
// (a request ledge_request missed, or a change straight from a status script): a latched tether wall jumps
// off the wall, anything else falls
unsafe fn no_ledge(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.boma();
    let kind = if is_latched(boma) { *FIGHTER_STATUS_KIND_WALL_JUMP } else { *FIGHTER_STATUS_KIND_FALL };
    boma.set_status_kind_interrupt(kind);
    1.into()
}

// the ledge catch's slide to the ledge
#[skyline::hook(replace = L2CFighterCommon_status_pre_CliffCatchMove)]
unsafe fn status_pre_CliffCatchMove(fighter: &mut L2CFighterCommon) -> L2CValue {
    no_ledge(fighter)
}

// the ledge catch
#[skyline::hook(replace = L2CFighterCommon_status_pre_CliffCatch)]
unsafe fn status_pre_CliffCatch(fighter: &mut L2CFighterCommon) -> L2CValue {
    no_ledge(fighter)
}

// the ledge hang
#[skyline::hook(replace = L2CFighterCommon_status_pre_CliffWait)]
unsafe fn status_pre_CliffWait(fighter: &mut L2CFighterCommon) -> L2CValue {
    no_ledge(fighter)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sub_fighter_general_term_is_cliff_check_pos,
            status_pre_CliffCatchMove,
            status_pre_CliffCatch,
            status_pre_CliffWait
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    skyline::install_hooks!(
        effect_ring,
        landing_effect_ring,
        landing_effect_flip_ring,
        play_down_se,
        play_landing_se,
        play_se
    );

    skyline::install_hooks!(
        divergence_is_status_cliff,
        divergence_hang_cliff_dir,
        divergence_hang_cliff_pos,
        divergence_hang_cliff_pos_3f,
        divergence_on_link_event
    );
    smashline::Agent::new("fighter")
        .status(Main, *FIGHTER_STATUS_KIND_AIR_LASSO_REACH, reach_main)
        .status(Main, *FIGHTER_STATUS_KIND_AIR_LASSO_HANG, hang_main)
        .status(Main, *FIGHTER_STATUS_KIND_AIR_LASSO_REWIND, rewind_main)
        .install();
}
