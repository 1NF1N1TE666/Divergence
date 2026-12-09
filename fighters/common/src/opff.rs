// Common opff: stick flick counters, dash landing, platform drops, landing transitional frame, edge momentum shifting and aerial fastfall
use super::*;

// hdr: the two stick flick counters are based on HDR's (fighters/common/src/opff/other.rs)
pub extern "C" fn left_stick_flick_counter(fighter: &mut L2CFighterCommon) {
    unsafe {
        if fighter.left_stick_x() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_X, u8::MAX as i32 - 1);
        } else if fighter.left_stick_x().signum() != fighter.prev_left_stick_x().signum() || fighter.prev_left_stick_x() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_X, 0);
        } else {
            VarModule::inc_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_X);
        }
        
        if fighter.left_stick_y() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y, u8::MAX as i32 - 1);
        } else if fighter.left_stick_y().signum() != fighter.prev_left_stick_y().signum()
        || fighter.prev_left_stick_y() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y, 0);
        } else {
            VarModule::inc_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y);
        }
    }
}

// right stick flick counter
pub extern "C" fn right_stick_flick_counter(fighter: &mut L2CFighterCommon) {
    unsafe {
        if fighter.right_stick_x() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_X, u8::MAX as i32 - 1);
        } else if fighter.right_stick_x().signum() != fighter.prev_right_stick_x().signum() || fighter.prev_right_stick_x() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_X, 0);
        } else {
            VarModule::inc_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_X);
        }
        
        if fighter.right_stick_y() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_Y, u8::MAX as i32 - 1);
        } else if fighter.right_stick_y().signum() != fighter.prev_right_stick_y().signum() || fighter.prev_right_stick_y() == 0.0 {
            VarModule::set_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_Y, 0);
        } else {
            VarModule::inc_int(fighter.battle_object, vars::common::instance::RIGHT_STICK_FLICK_Y);
        }
    }
}

// dash on landing from a jump or fall
pub unsafe extern "C" fn dash_land(fighter: &mut L2CFighterCommon) {
    if !fighter.is_situation(*SITUATION_KIND_AIR)
    || !(fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_JUMP,
        *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL
    ]) || CancelModule::is_enable_cancel(fighter.module_accessor)) {
        return;
    }
    let stick_x = fighter.left_stick_x();
    if stick_x.abs() < fighter.get_param_float("common", "dash_stick_x")
    || VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_X) > fighter.get_param_int("common", "dash_flick_x") {
        return;
    }
    let pos = *PostureModule::pos(fighter.module_accessor);
    let bottom_offset = VarModule::get_float(fighter.object(), vars::common::instance::ECB_BOTTOM_Y_OFFSET);
    let center_offset = VarModule::get_float(fighter.object(), vars::common::instance::ECB_CENTER_Y_OFFSET);
    let top = Vector2f::new(pos.x, pos.y + (center_offset * 2.0) - bottom_offset);
    let bottom = Vector2f::new(pos.x, pos.y + bottom_offset - 0.01);
    let platform_pos = &mut Vector2f::zero();
    let stage_pos = &mut Vector2f::zero();
    let hit_any = GroundModule::line_segment_check(fighter.module_accessor, &top, &bottom, &Vector2f::zero(), platform_pos, true);
    let hit_stage = GroundModule::line_segment_check(fighter.module_accessor, &top, &bottom, &Vector2f::zero(), stage_pos, false);
    if hit_any == 0 as *const *const u64
    || hit_stage != 0 as *const *const u64 {
        return;
    }
    GroundModule::clear_pass_floor(fighter.module_accessor);
    PostureModule::set_pos(fighter.module_accessor, &Vector3f::new(pos.x, platform_pos.y + 0.1, pos.z));
    GroundModule::attach_ground(fighter.module_accessor, false);
    StatusModule::set_situation_kind(fighter.module_accessor, SituationKind(*SITUATION_KIND_GROUND), true);
    GroundModule::correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
    PostureModule::set_lr(fighter.module_accessor, stick_x.signum());
    PostureModule::update_rot_y_lr(fighter.module_accessor);
    fighter.change_status_req(*FIGHTER_STATUS_KIND_DASH, true);
}

// platform drop from statuses vanilla doesn't allow it in
pub unsafe extern "C" fn pass_statuses(fighter: &mut L2CFighterCommon) {
    if GroundModule::is_passable_ground(fighter.module_accessor)
    && VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_Y) < 4
    && fighter.left_stick_y() < fighter.get_param_float("common", "pass_stick_y")
    && fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_RUN,
        *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_ON,
        *FIGHTER_STATUS_KIND_GUARD_OFF
    ]) {
        fighter.change_status_req(*FIGHTER_STATUS_KIND_PASS, true);
    }

    if fighter.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR)
    && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_ALL)
    && VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_Y) < 4
    && fighter.left_stick_y() < fighter.get_param_float("common", "pass_stick_y") {
        GroundModule::clear_pass_floor(fighter.module_accessor);
    }
}

// claude code: Brawl's transitional frame (Second Jump Recovery), stretched over all of common landing lag
// (LANDING, LANDING_LIGHT, LANDING_ATTACK_AIR; not special fall landing or fighters' own). Every frame of it
// counts as airborne and grounded at once: landing gave the jumps back, and a jump or special input puts
// the fighter back in the air with an air action. The jump count is set to 1, as after a ground jump, so the
// double jump uses up an air jump like Brawl's; chaining another needs another landing (Brawl's ISJR).
// A jump wins over a special or aerial pressed on the same frame: those can then come out of the double
// jump's first frame, as Brawl's SJR double jump allowed. An aerial lands at once (Brawl's landing-hitbox
// aerial), so it swaps this landing lag for that aerial's landing and its landing hitbox. A landing with
// a hitbox out has no transitional frame, so landing hitboxes can't cancel into each other forever
pub unsafe extern "C" fn landing_transition(fighter: &mut L2CFighterCommon) {
    if !fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR
    ])
    || StatusModule::is_changing(fighter.module_accessor)
    || !fighter.is_situation(*SITUATION_KIND_GROUND)
    || landing_has_hitbox(fighter) {
        return;
    }
    let jump = fighter.boma().is_cat_flag(Cat1::Jump | Cat1::JumpButton) && fighter.get_jump_count_max() >= 2;
    let special = fighter.boma().is_cat_flag(Cat1::SpecialAny);
    let aerial = fighter.boma().is_cat_flag(
        Cat1::AttackN | Cat1::AttackS3 | Cat1::AttackHi3 | Cat1::AttackLw3 | Cat1::AttackS4 | Cat1::AttackHi4 | Cat1::AttackLw4
        | Cat1::AttackAirN | Cat1::AttackAirF | Cat1::AttackAirB | Cat1::AttackAirHi | Cat1::AttackAirLw
    );
    if !jump && !special && !aerial {
        return;
    }
    landing_transition_situation(fighter, *SITUATION_KIND_AIR);
    fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    if jump {
        fighter.change_status(FIGHTER_STATUS_KIND_JUMP_AERIAL.into(), true.into());
        return;
    }
    // the air special and aerial checks, with their terms switched on as in a fall. the hooks still
    // refuse locked specials
    let boma = fighter.module_accessor;
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ATTACK);
    for term in [
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR
    ] {
        WorkModule::enable_transition_term(boma, term);
    }
    if (special && fighter.sub_transition_group_check_air_special().get_bool())
    || (aerial && fighter.sub_transition_group_check_air_attack().get_bool()) {
        return;
    }
    // nothing came out: still on the ground, in landing lag
    landing_transition_situation(fighter, *SITUATION_KIND_GROUND);
    fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
}

// true = the landing has a hitbox out this frame (any of hitbox ids 0-15)
unsafe fn landing_has_hitbox(fighter: &mut L2CFighterCommon) -> bool {
    (0..16).any(|id| AttackModule::is_attack(fighter.module_accessor, id, false))
}

// sets the situation, ground correction and the status script's copy of the situation together
unsafe fn landing_transition_situation(fighter: &mut L2CFighterCommon, situation: i32) {
    let correct = if situation == *SITUATION_KIND_AIR { *GROUND_CORRECT_KIND_AIR } else { *GROUND_CORRECT_KIND_GROUND };
    StatusModule::set_situation_kind(fighter.module_accessor, SituationKind(situation), true);
    GroundModule::correct(fighter.module_accessor, GroundCorrectKind(correct));
    fighter.global_table[globals::SITUATION_KIND] = situation.into();
}

// claude code: Brawl's edge momentum shifting. A special started on the ground just before the edge
// slides off and restarts as its air version (slide_off_request, lua_bind_hook.rs), which saves the
// ground speed it left with in EDGE_MOMENTUM_X. That speed glides the fighter on top of the special's
// own movement, slowing by their air_brake_x each frame, so the air special's stall or brake doesn't
// eat the dash. The timing comes for free: started early, the ground special has already braked to
// almost nothing; started late, the fighter left the edge in a fall and gets a plain air special.
// The glide ends once the special chain ends (any common status), on landing, or at zero speed.
// Hitlag pauses it
pub unsafe extern "C" fn edge_momentum_shift(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let speed = VarModule::get_float(object, vars::common::instance::EDGE_MOMENTUM_X);
    if speed == 0.0 {
        return;
    }
    if !fighter.is_situation(*SITUATION_KIND_AIR)
    || fighter.status() < *FIGHTER_STATUS_KIND_SPECIAL_N {
        VarModule::set_float(object, vars::common::instance::EDGE_MOMENTUM_X, 0.0);
        return;
    }
    if StopModule::is_stop(fighter.module_accessor) {
        return;
    }
    let mut pos = *PostureModule::pos(fighter.module_accessor);
    pos.x += speed;
    PostureModule::set_pos(fighter.module_accessor, &pos);
    let brake = fighter.get_param_float("air_brake_x", "");
    let next = (speed.abs() - brake).max(0.0) * speed.signum();
    VarModule::set_float(object, vars::common::instance::EDGE_MOMENTUM_X, next);
}

// aerial fastfall on hit
pub unsafe extern "C" fn attack_air_fastfall_hitfall(fighter: &mut L2CFighterCommon) {
    if fighter.is_situation(*SITUATION_KIND_AIR)
    && fighter.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR) 
    && !StatusModule::is_changing(fighter.module_accessor) {
        if fighter.left_stick_y() <= -0.6 && VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_Y) < 4
        && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
            fighter.on_flag(*FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_DIVE);
        } else {
            fighter.sub_air_check_dive();
        }
    }
}

// hdr: based on HDR's sys_line hook (fighters/common/src/opff/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sys_line_system_control_fighter)]
pub unsafe fn sys_line_system_control_fighter_hook(fighter: &mut L2CFighterCommon) -> L2CValue {
    VarModule::set_int(fighter.battle_object, vars::common::instance::STATUS_REQUESTS_THIS_FRAME, 0);
    let ret = original!()(fighter);
    left_stick_flick_counter(fighter);
    right_stick_flick_counter(fighter);
    general_statuses::shield::parry_reward(fighter);
    general_statuses::damage::bounce_collision(fighter);
    general_statuses::damage::ground_meteor_rebound(fighter);
    general_statuses::damage::record_launch_speed(fighter);
    general_statuses::down::forced_down(fighter);
    general_statuses::sdi_reset(fighter);
    general_statuses::shield::shield_respawn(fighter);
    function_hooks::lua_bind_hook::slide_off_ground_globals(fighter);
    modes::faux_air_frame(fighter);
    ret
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sys_line_system_control_fighter_hook
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    smashline::Agent::new("fighter")
        .on_line(Main, dash_land)
        .on_line(Main, function_hooks::lua_bind_hook::slide_off_air)
        .on_line(Main, function_hooks::lua_bind_hook::slide_off_own_status)
        .on_line(Main, pass_statuses)
        .on_line(Main, general_statuses::shield::parry_window)
        .on_line(Main, general_statuses::walljump::wall_jump_count_reset)
        .on_line(Main, general_statuses::walljump::wall_jump_anytime)
        .on_line(Main, function_hooks::lua_bind_hook::no_special_fall)
        .on_line(Main, general_statuses::damage::non_tumble_di)
        .on_line(Main, general_statuses::damage::drift_di)
        .on_line(Main, general_statuses::damage::hitstun_z_drop)
        .on_line(Main, attack_air_fastfall_hitfall)
        .on_line(Main, landing_transition)
        .on_line(Main, edge_momentum_shift)
        .on_line(Main, modes::aura_fighter_frame)
        .on_line(Main, modes::monado_fighter_frame)
        .install();
}
