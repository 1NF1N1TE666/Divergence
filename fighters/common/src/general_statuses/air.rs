// air movement: wall jumps, super jumps, double jump cancels and footstools
use super::*;
use globals::*;

// claude code: a standard wall jump gives back the aerial specials used this airtime: the no-special-fall locks
// (function_hooks/requests.rs), and every fighter's own locks through the lock override below. hop flags
// (a special's lift only once per airtime) are left alone for now

// claude code: lock override. whatever a fighter keeps its "once per airtime" locks in, the game asks two things
// before an air special starts (L2CFighterCommon::sub_transition_group_check_air_special): is the special's
// transition term on, and does the fighter's USE_SPECIAL_* callback (global 0x38-0x3B) allow it. a lock has to
// answer no to one of them. so a special started in the air (AIR_USED) is marked REFRESHED by a wall jump, and
// until it's used again, both questions answer yes for it in the fighter's free air statuses. resource checks
// (Robin's tomes, Hero's MP, Steve's materials, Inkling's ink) answer through the same two, so a refreshed
// special skips those as well
pub const SPECIALS: [(i32, i32, i32); 4] = [
    (vars::common::instance::SPECIAL_N_AIR_USED, vars::common::instance::SPECIAL_N_REFRESHED, USE_SPECIAL_N_CALLBACK),
    (vars::common::instance::SPECIAL_S_AIR_USED, vars::common::instance::SPECIAL_S_REFRESHED, USE_SPECIAL_S_CALLBACK),
    (vars::common::instance::SPECIAL_HI_AIR_USED, vars::common::instance::SPECIAL_HI_REFRESHED, USE_SPECIAL_HI_CALLBACK),
    (vars::common::instance::SPECIAL_LW_AIR_USED, vars::common::instance::SPECIAL_LW_REFRESHED, USE_SPECIAL_LW_CALLBACK),
];

// a special status was asked for (requests.rs, the status request filter)
pub unsafe fn note_special_start(boma: &mut BattleObjectModuleAccessor, status_kind: i32) {
    // index of a special status in SPECIALS
    let Some(index) = ([*FIGHTER_STATUS_KIND_SPECIAL_N, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_STATUS_KIND_SPECIAL_LW]
        .iter()
        .position(|kind| *kind == status_kind)) else { return };
    let (air_used, refreshed, _) = SPECIALS[index];
    VarModule::off_flag(boma.object(), refreshed);
    if !boma.is_situation(*SITUATION_KIND_GROUND) {
        VarModule::on_flag(boma.object(), air_used);
    }
}

// the transition term side (function_hooks/requests.rs)
pub unsafe fn is_term_forced(boma: &mut BattleObjectModuleAccessor, term: i32) -> bool {
    if !boma.is_fighter() || !VarModule::is_flag(boma.object(), vars::common::instance::SPECIALS_FORCED) {
        return false;
    }
    // index of a special's transition term in SPECIALS
    (if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N_COMMAND, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N2_COMMAND].contains(&term) {
        Some(0)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S_COMMAND].contains(&term) {
        Some(1)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI_COMMAND].contains(&term) {
        Some(2)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW_COMMAND].contains(&term) {
        Some(3)
    } else {
        None
    }).map_or(false, |index| VarModule::is_flag(boma.object(), SPECIALS[index].1))
}

// the callback side: a refreshed special's USE_SPECIAL callback is taken out for the check, then put back
#[skyline::hook(replace = L2CFighterCommon_sub_transition_group_check_air_special)]
unsafe fn sub_transition_group_check_air_special(fighter: &mut L2CFighterCommon) -> L2CValue {
    let is_free_air = fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL,
        *FIGHTER_STATUS_KIND_JUMP,
        *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_WALL_JUMP,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ]);
    if !is_free_air || !SPECIALS.iter().any(|(_, refreshed, _)| VarModule::is_flag(fighter.battle_object, *refreshed)) {
        return original!()(fighter);
    }
    let mut callbacks = vec![];
    for (_, refreshed, slot) in SPECIALS {
        if VarModule::is_flag(fighter.battle_object, refreshed) && fighter.global_table[slot].get_bool() {
            callbacks.push((slot, fighter.global_table[slot].get_ptr()));
            fighter.global_table[slot].assign(&L2CValue::Bool(false));
        }
    }
    VarModule::on_flag(fighter.battle_object, vars::common::instance::SPECIALS_FORCED);
    let ret = original!()(fighter);
    VarModule::off_flag(fighter.battle_object, vars::common::instance::SPECIALS_FORCED);
    for (slot, callback) in callbacks {
        fighter.global_table[slot].assign(&L2CValue::Ptr(callback as _));
    }
    ret
}

// claude code: a wall jump off a tether: no limit, weaker (get_param.rs), and it gives nothing back. runs the status' own main and
// puts the standard wall jump count back after it
pub unsafe fn tether_wall_jump(fighter: &mut L2CFighterCommon, main: impl FnOnce(&mut L2CFighterCommon) -> L2CValue) -> L2CValue {
    VarModule::on_flag(fighter.battle_object, vars::common::status::TETHER_WALL_JUMP);
    let count = fighter.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_WALL_JUMP_COUNT);
    let ret = main(fighter);
    fighter.set_int(count, *FIGHTER_INSTANCE_WORK_ID_INT_WALL_JUMP_COUNT);
    ret
}

// the wall jump running came off a tether. the game also reads its params before the fighter's VarModule exists
pub unsafe fn is_tether_wall_jump(boma: &mut BattleObjectModuleAccessor) -> bool {
    VarModule::has_var_module(boma.object())
    && VarModule::is_flag(boma.object(), vars::common::status::TETHER_WALL_JUMP)
}

// the common WALL_JUMP Main, hooked the way HDR hooks common statuses. a smashline "fighter" status is
// skipped on any costume a moveset claims (Knuckles' slots), so it can't be relied on
#[skyline::hook(replace = L2CFighterCommon_status_wall_jump)]
unsafe fn status_wall_jump(fighter: &mut L2CFighterCommon) -> L2CValue {
    if grab::is_latched(fighter.boma()) {
        grab::leave_wall(fighter);
        let original = original!();
        return tether_wall_jump(fighter, |fighter| original(fighter));
    }
    // marks every special used this airtime as given back
    for (air_used, refreshed, _) in SPECIALS {
        if VarModule::is_flag(fighter.battle_object, air_used) {
            VarModule::on_flag(fighter.battle_object, refreshed);
        }
        VarModule::off_flag(fighter.battle_object, air_used);
    }
    for flag in general_statuses::specials::special_used_flags() {
        VarModule::off_flag(fighter.battle_object, flag);
    }
    // every air jump back (count 1 = only the ground jump used), so multi-jumpers get all of theirs
    if fighter.get_num_used_jumps() > 1 {
        fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    }
    original!()(fighter)
}

// claude code: wall jumps out of the states that come right before special fall, and more. any air state, specials included,
// can wall jump, hitboxes out or not, except around hitlag (wall_jump_lock). it runs the same wall jump test falling does (try_wall_jump: one per airtime,
// facing either way), and the wall jump itself gives the specials back like any other
//
// which air states: the fighter's own moves only, as an allow-list (wall_jump_anytime_status). the
// first version allowed every air state but a list of exceptions, and that let a fighter being carried
// by a command grab or an inhale (CATCHED_*, SWALLOWED_*: common statuses no list caught all of), or
// one in a Final Smash, wall jump out of it mid-link, which can crash the game; CPUs flick toward walls
// all the time. a fighter holding someone (capture link) or in a Final Smash is left out too
pub unsafe extern "C" fn wall_jump_anytime(fighter: &mut L2CFighterCommon) {
    if !fighter.is_situation(*SITUATION_KIND_AIR)
    || StatusModule::is_changing(fighter.module_accessor)
    || StopModule::is_stop(fighter.module_accessor)
    || !wall_jump_anytime_status(fighter.status())
    || fighter.boma().is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL)
    || LinkModule::get_node_object_id(fighter.module_accessor, *LINK_NO_CAPTURE) as u32 != *BATTLE_OBJECT_ID_INVALID as u32 {
        return;
    }
    try_wall_jump(fighter);
}

// claude code: the air states wall_jump_anytime covers: falling, jumping, aerials and Zair, plus the
// fighter's specials, and being footstooled, which still allows nothing else. specials and every fighter's own statuses sit at SPECIAL_N and up; everything
// done TO a fighter (hitstun, grabs, command grabs, inhales, burying...) is a common status below it
fn wall_jump_anytime_status(status_kind: i32) -> bool {
    status_kind >= *FIGHTER_STATUS_KIND_SPECIAL_N
    || [
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL,
        *FIGHTER_STATUS_KIND_FALL_SPECIAL,
        *FIGHTER_STATUS_KIND_JUMP,
        *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_AIR_LASSO,
        *FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_TREAD_FALL
    ].contains(&status_kind)
}

// every frame: the wall jump count starts over on the ground, on landing a hit, in hitstun and on a new stock
pub unsafe extern "C" fn wall_jump_count_reset(fighter: &mut L2CFighterCommon) {
    if !fighter.is_situation(*SITUATION_KIND_AIR)
    || AttackModule::is_infliction(fighter.module_accessor, *COLLISION_KIND_MASK_HIT)
    || fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH,
        *FIGHTER_STATUS_KIND_WIN,
        *FIGHTER_STATUS_KIND_LOSE,
        *FIGHTER_STATUS_KIND_ENTRY,
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL,
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_GIMMICK_SPRING_JUMP
    ]) {
        fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_WALL_JUMP_COUNT);
    }
}

// super jumps: a down flick during (or just before) the jump squat, and the flick tracker behind them

// a flick nothing can use anymore
pub const SPENT: i32 = 0xFF;

// claude code: super jumps, set on the launch speeds as JUMP starts. full hop: the height times SUPER_JUMP_MUL, the
// distance divided by it. short hop: the reverse. the double jump stays. height goes by the launch
// speed squared (less the half frame of gravity the game adds on), and airtime by its square root, so the sideways
// speed is corrected for the airtime. the speed a dash or run gave the jump is kept whole on both
#[skyline::hook(replace = L2CFighterCommon_status_Jump_sub)]
unsafe fn status_Jump_sub_hook(fighter: &mut L2CFighterCommon, arg1: L2CValue, arg2: L2CValue) -> L2CValue {
    let ret = call_original!(fighter, arg1, arg2);
    // super jump input: down flick during JUMP_SQUAT, or up to the input buffer (common `precede`) before it
    let boma = fighter.module_accessor;
    let is_super_jump_input = if !fighter.is_status(*FIGHTER_STATUS_KIND_JUMP)
    || StatusModule::prev_status_kind(boma, 0) != *FIGHTER_STATUS_KIND_JUMP_SQUAT {
        false
    } else {
        let window = WorkModule::get_param_int(boma, hash40("jump_squat_frame"), 0) + 1
            + fighter.get_param_int("common", "precede");
        VarModule::get_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME) < window
    };
    if !is_super_jump_input {
        return ret;
    }
    // uses the flick up, so it can't give a second super jump or a platform cancel (opff.rs) as the jump rises
    VarModule::set_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME, SPENT);
    VarModule::set_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y, u8::MAX as i32 - 1);
    VarModule::on_flag(fighter.battle_object, vars::common::status::SUPER_JUMP);
    let (height, distance): (f32, f32) = if fighter.is_flag(*FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_JUMP_MINI) {
        (1.0 / VarModule::get_float(fighter.battle_object, vars::common::tuning::SUPER_JUMP_MUL), VarModule::get_float(fighter.battle_object, vars::common::tuning::SUPER_JUMP_MUL))
    } else {
        (VarModule::get_float(fighter.battle_object, vars::common::tuning::SUPER_JUMP_MUL), 1.0 / VarModule::get_float(fighter.battle_object, vars::common::tuning::SUPER_JUMP_MUL))
    };
    let half_gravity = fighter.get_param_float("air_accel_y", "") * 0.5;
    // the jump's own sideways speed is the stick's share. anything else in it came from the ground
    let stick_speed = fighter.left_stick_x() * fighter.get_param_float("jump_speed_x", "");
    let ground_speed = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_CONTROL) - stick_speed;
    let speed_x = stick_speed * distance / height.sqrt() + ground_speed;
    let limit = speed_x.abs().max(fighter.get_param_float("run_speed_max", ""));
    let speed_y = (fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_GRAVITY) - half_gravity) * height.sqrt() + half_gravity;
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, limit, 0.0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, speed_x, 0.0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, speed_y);
    ret
}

// double jump cancels: aerials and other air statuses keep the double jump's rise while they start

// hdr: based on HDR's double jump cancel (fighters/common/src/djc.rs)
unsafe fn dj_cancel(fighter: &mut L2CFighterCommon) {
    fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
    let speed_x = KineticModule::get_sum_speed_x(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL);
    let speed_y = KineticModule::get_sum_speed_y(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL);
    sv_kinetic_energy!(reset_energy, fighter, FIGHTER_KINETIC_ENERGY_ID_MOTION, ENERGY_MOTION_RESET_TYPE_AIR_TRANS_2ND, 0.0, 0.0, 0.0, 0.0, 0.0);
    KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_MOTION_FALL);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, speed_x, 0.0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, speed_y.clamp(-2.5, 2.5));
}

// aerial main: common aerial setup, then the loop
unsafe extern "C" fn attack_air_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_attack_air_common(false.into());
    MotionModule::set_trans_move_speed_no_scale(fighter.module_accessor, true);
    fighter.sub_shift_status_main(L2CValue::Ptr(attack_air_main_loop as *const () as _))
}

// aerial main loop: keeps the inherited double jump motion moving the fighter
unsafe extern "C" fn attack_air_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.status_AttackAir_Main_common().get_bool() {
        return 1.into();
    }
    fighter.sub_air_check_superleaf_fall_slowly();
    if !fighter.global_table[IS_STOPPING].get_bool() {
        fighter.sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec_fix_pos();
    }
    0.into()
}

// true when a Peach-style floater's aerial comes out of her float
unsafe fn is_from_float(fighter: &mut L2CFighterCommon) -> bool {
    let prev_status = fighter.global_table[PREV_STATUS_KIND].get_i32();
    prev_status == *FIGHTER_PEACH_STATUS_KIND_UNIQ_FLOAT || prev_status == *FIGHTER_PEACH_STATUS_KIND_UNIQ_FLOAT_START
}

// aerial init for Peach-style floaters: her own has no double jump motion, and attack_air_main needs its init to start the aerial
unsafe extern "C" fn attack_air_init_float(fighter: &mut L2CFighterCommon) -> L2CValue {
    if is_from_float(fighter) {
        return fighter.sub_attack_air_uniq_process_init();
    }
    attack_air_init_inherit(fighter)
}

// aerial main for Peach-style floaters: out of a float the original runs
unsafe extern "C" fn attack_air_main_float(fighter: &mut L2CFighterCommon) -> L2CValue {
    if is_from_float(fighter) {
        return smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_ATTACK_AIR)(fighter);
    }
    attack_air_main(fighter)
}

// aerial init: starts the inherited double jump motion
unsafe extern "C" fn attack_air_init_inherit(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_attack_air_inherit_jump_aerial_motion_uniq_process_init();
    0.into()
}

// aerial exec: runs the inherited double jump motion
unsafe extern "C" fn attack_air_exec_inherit(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec();
    0.into()
}

// aerial exit: ends the inherited double jump motion
unsafe extern "C" fn attack_air_exit_inherit(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_attack_air_inherit_jump_aerial_motion_uniq_process_exit();
    0.into()
}

// Kazuya's aerial Pre: the original status
unsafe extern "C" fn attack_air_pre_demon(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
    smashline::original_status(Pre, fighter, *FIGHTER_STATUS_KIND_ATTACK_AIR)(fighter)
}

// init of the double jump motion carried under an aerial
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_attack_air_inherit_jump_aerial_motion_uniq_process_init)]
unsafe fn sub_attack_air_inherit_jump_aerial_motion_uniq_process_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[FIGHTER_KIND] == FIGHTER_KIND_DEMON {
        return call_original!(fighter);
    }
    let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
    let frame = fighter.motion_frame();

    fighter.sub_attack_air_kind();
    if (motion_kind == hash40("jump_aerial_f") || motion_kind == hash40("jump_aerial_b"))
    && !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_IGNORE_2ND_MOTION) {
        MotionModule::add_motion_2nd(fighter.module_accessor, Hash40::new_raw(motion_kind), frame, 1.0, false, 1.0);
        MotionModule::set_weight(fighter.module_accessor, 1.0, true);
        if fighter.boma().is_button_on(Buttons::Jump) || frame < 2.0 {
            KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_JUMP_AERIAL_MOTION_2ND);
        } else {
            dj_cancel(fighter);
        }
    } else {
        fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
        KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_MOTION_FALL);
    }
    let _ = fighter.sub_attack_air_uniq_process_init();
    0.into()
}

// exec of the double jump motion carried under an aerial
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec)]
unsafe fn sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    if KineticModule::get_kinetic_type(fighter.module_accessor) == *FIGHTER_KINETIC_TYPE_JUMP_AERIAL_MOTION_2ND
    && fighter.global_table[FIGHTER_KIND] != FIGHTER_KIND_DEMON
    && MotionModule::frame_2nd(fighter.module_accessor) >= 2.0
    && fighter.global_table[CURRENT_FRAME].get_i32() <= 6
    && fighter.boma().is_button_off(Buttons::Jump) {
        dj_cancel(fighter);
    }
    call_original!(fighter)
}

// footstools: an airborne foe drifts but can't act until they land in the grounded reaction, which lasts LAG_FRAME frames

// claude code: plays the crouch and the rise at the one rate that fits both in LAG_FRAME. the rise ends at its cancel frame
unsafe fn set_lag_rate(fighter: &mut L2CFighterCommon, crouch: Hash40, rise: Hash40) {
    let boma = fighter.module_accessor;
    let mut rise_frame = FighterMotionModuleImpl::get_cancel_frame(boma, rise, true);
    if rise_frame <= 0.0 {
        rise_frame = MotionModule::end_frame_from_hash(boma, rise);
    }
    let length = MotionModule::end_frame_from_hash(boma, crouch) + rise_frame;
    if length > 0.0 {
        MotionModule::set_rate(boma, length / VarModule::get_float(fighter.battle_object, vars::common::tuning::LAG_FRAME));
    }
}

// grounded crouch: standard lag
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamage)]
unsafe fn status_TreadDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    set_lag_rate(fighter, Hash40::new("step_pose"), Hash40::new("step_pose_back"));
    ret
}

// grounded rise: standard lag
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamageRv)]
unsafe fn status_TreadDamageRv(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    set_lag_rate(fighter, Hash40::new("step_pose"), Hash40::new("step_pose_back"));
    ret
}

// Piranha Plant's crouch in the pot: standard lag
unsafe extern "C" fn packun_squat_tread_damage_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE)(fighter);
    set_lag_rate(fighter, Hash40::new("squat_step_pose"), Hash40::new("squat_step_pose_back"));
    ret
}

// Piranha Plant's rise in the pot: standard lag
unsafe extern "C" fn packun_squat_tread_damage_rv_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE_RV)(fighter);
    set_lag_rate(fighter, Hash40::new("squat_step_pose"), Hash40::new("squat_step_pose_back"));
    ret
}

// claude code: a footstooled foe who touches the ground starts the grounded reaction, not a knockdown. true = status changed
unsafe fn land(fighter: &mut L2CFighterCommon) -> bool {
    if fighter.global_table[globals::SITUATION_KIND] != SITUATION_KIND_GROUND {
        return false;
    }
    fighter.change_status(FIGHTER_STATUS_KIND_TREAD_DAMAGE.into(), false.into());
    true
}

// aerial reaction main loop, landing first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamageAir_Main)]
unsafe fn status_TreadDamageAir_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if land(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// aerial fall main loop, landing first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadFall_Main)]
unsafe fn status_TreadFall_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if land(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// claude code: both aerial footstooled statuses and both aerial sleeps drift like a normal fall (requests.rs, init_settings).
// the foe stops dead first
pub unsafe fn free_drift_kinetic(boma: &mut BattleObjectModuleAccessor, kinetic_type: i32) -> i32 {
    if !boma.is_fighter() {
        return kinetic_type;
    }
    if boma.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_SLEEP_FALL,
        *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_FALL
    ]) {
        KineticModule::clear_speed_all(boma);
        return *FIGHTER_KINETIC_TYPE_FALL;
    }
    if boma.is_status(*FIGHTER_STATUS_KIND_TREAD_FALL) {
        return *FIGHTER_KINETIC_TYPE_FALL;
    }
    kinetic_type
}

// claude code: the wall jump test itself, without the fighter's own callback (global 0x31) the hook
// below runs first. that callback belongs to the statuses that set it up; wall_jump_anytime
// (air.rs) calls this from any air state, where the callback would loop back into the wall
// jump check and overflow the stack. true = wall jumping now
pub unsafe fn try_wall_jump(fighter: &mut L2CFighterCommon) -> bool {
    if fighter.global_table[SITUATION_KIND].get_i32() != *SITUATION_KIND_AIR
    || fighter.is_status(*FIGHTER_STATUS_KIND_WALL_JUMP)
    || VarModule::get_int(fighter.battle_object, vars::common::instance::WALL_JUMP_LOCK) > 0
    || fighter.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_WALL_JUMP_COUNT) >= VarModule::get_int(fighter.battle_object, vars::common::tuning::WALL_JUMP_MAX)
    || fighter.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_DISABLE_WALL_JUMP_FRAME) > 0 {
        return false;
    }

    if fighter.boma().is_button_trigger(Buttons::Jump)
    && WorkModule::get_param_int(fighter.module_accessor, hash40("wall_jump_type"), 0) == *FIGHTER_WALL_JUMP_TYPE_NORMAL
    && face_wall(fighter) {
        // the press is the wall jump's, so it can't also start a double jump this frame
        ControlModule::clear_command_one(fighter.module_accessor, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_JUMP);
        ControlModule::clear_command_one(fighter.module_accessor, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_JUMP_BUTTON);
        fighter.change_status(FIGHTER_STATUS_KIND_WALL_JUMP.into(), true.into());
        return true;
    }
    false
}

// claude code: Divergence's wall jump input: a wall beside them, upright or
// slanted up to grab::WALL_ANGLE_MAX off upright, and a press of the jump button. it replaces vanilla's
// check (sub_fighter_general_term_is_can_wall_jump, decompiled), which wanted a flick away from
// the wall (wall_jump_stick_x within wall_jump_flick_x frames), a slow enough speed off it
// (wall_jump_enable_x_speed), and only took what the engine calls a wall touch (GroundModule::is_touch
// LEFT/RIGHT + is_attachable), which leaves slanted walls out. the wall is found the way the tether's
// grab::wall_hit finds one: a ray, the angle read off the wall's normal, here 4 and 10 units up from
// their feet and 8 out to each side (all times their scale). the nearest wall wins
const WALL_HEIGHTS: [f32; 2] = [4.0, 10.0];

// true = a wall is beside them, and they're turned to face it, the way a wall jump starts
unsafe fn face_wall(fighter: &mut L2CFighterCommon) -> bool {
    let boma = fighter.module_accessor;
    let scale = PostureModule::scale(boma);
    let x = PostureModule::pos_x(boma);
    let mut nearest: Option<(f32, f32)> = None; // (distance, side: 1 = wall on the right)
    for side in [-1.0f32, 1.0] {
        for height in WALL_HEIGHTS {
            let start = Vector2f::new(x, PostureModule::pos_y(boma) + height * scale);
            let ray = Vector2f::new(VarModule::get_float(fighter.battle_object, vars::common::tuning::WALL_REACH) * side * scale, 0.0);
            if let Some(pos) = grab::wall_hit(boma, &start, &ray) {
                let distance = (pos.x - x).abs();
                if nearest.map_or(true, |(best, _)| distance < best) {
                    nearest = Some((distance, side));
                }
            }
        }
    }
    let Some((_, side)) = nearest else { return false };
    PostureModule::set_lr(boma, side);
    PostureModule::update_rot_y_lr(boma);
    true
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = L2CFighterCommon_sub_transition_group_check_air_wall_jump)]
unsafe fn sub_transition_group_check_air_wall_jump(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[0x31].get_bool() {
        let callable: extern "C" fn(&mut L2CFighterCommon) -> L2CValue = std::mem::transmute(fighter.global_table[0x31].get_ptr());
        if callable(fighter).get_bool() {
            return true.into();
        }
    }
    try_wall_jump(fighter).into()
}

// claude code: no wall clings for anyone. every wall is a wall jump instead (try_wall_jump
// above). the game asks this before any fighter clings, so a no here covers every path into ATTACH_WALL
#[skyline::hook(replace = L2CFighterCommon_sub_fighter_general_term_is_can_attach_wall)]
unsafe fn sub_fighter_general_term_is_can_attach_wall(_fighter: &mut L2CFighterCommon) -> L2CValue {
    false.into()
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sub_transition_group_check_air_wall_jump,
            sub_fighter_general_term_is_can_attach_wall,
            status_wall_jump,
            sub_transition_group_check_air_special,
            status_Jump_sub_hook,
            sub_attack_air_inherit_jump_aerial_motion_uniq_process_init,
            sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec,
            status_TreadDamage,
            status_TreadDamageRv,
            status_TreadDamageAir_Main,
            status_TreadFall_Main
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    for kind in ["ness", "lucas", "mewtwo", "trail"] {
        smashline::Agent::new(kind)
            .status(Main, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_main)
            .install();
    }
    for kind in ["peach", "daisy"] {
        smashline::Agent::new(kind)
            .status(Init, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_init_float)
            .status(Main, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_main_float)
            .status(Exec, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_exec_inherit)
            .install();
    }
    smashline::Agent::new("yoshi")
        .status(Init, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_init_inherit)
        .status(Main, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_main)
        .status(Exec, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_exec_inherit)
        .status(Exit, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_exit_inherit)
        .install();
    smashline::Agent::new("demon")
        .status(Pre, *FIGHTER_STATUS_KIND_ATTACK_AIR, attack_air_pre_demon)
        .install();
    smashline::Agent::new("packun")
        .status(Main, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE, packun_squat_tread_damage_main)
        .status(Main, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE_RV, packun_squat_tread_damage_rv_main)
        .install();
}
