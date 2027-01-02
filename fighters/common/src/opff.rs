use super::*;

// hdr: the stick flick counters are based on HDR's (fighters/common/src/opff/other.rs)
unsafe fn count_flick(fighter: &mut L2CFighterCommon, id: i32, stick: f32, prev_stick: f32) {
    if stick == 0.0 {
        VarModule::set_int(fighter.battle_object, id, u8::MAX as i32 - 1);
    } else if prev_stick == 0.0 || stick.signum() != prev_stick.signum() {
        VarModule::set_int(fighter.battle_object, id, 0);
    } else {
        VarModule::inc_int(fighter.battle_object, id);
    }
}

// frames since each stick last left the middle or crossed it, per axis
pub unsafe extern "C" fn stick_flick_counters(fighter: &mut L2CFighterCommon) {
    let (x, prev_x) = (fighter.left_stick_x(), fighter.prev_left_stick_x());
    count_flick(fighter, vars::common::instance::LEFT_STICK_FLICK_X, x, prev_x);
    let (y, prev_y) = (fighter.left_stick_y(), fighter.prev_left_stick_y());
    count_flick(fighter, vars::common::instance::LEFT_STICK_FLICK_Y, y, prev_y);
    let (x, prev_x) = (fighter.right_stick_x(), fighter.prev_right_stick_x());
    count_flick(fighter, vars::common::instance::RIGHT_STICK_FLICK_X, x, prev_x);
    let (y, prev_y) = (fighter.right_stick_y(), fighter.prev_right_stick_y());
    count_flick(fighter, vars::common::instance::RIGHT_STICK_FLICK_Y, y, prev_y);
}

pub unsafe extern "C" fn pass_statuses(fighter: &mut L2CFighterCommon) {
    if fighter.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR)
    && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_ALL)
    && VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_Y) < 4
    && fighter.left_stick_y() < fighter.get_param_float("common", "pass_stick_y") {
        GroundModule::clear_pass_floor(fighter.module_accessor);
    }
}

pub unsafe extern "C" fn platform_cancel(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let boma = fighter.module_accessor;
    if StatusModule::is_changing(boma) {
        return;
    }
    let is_rise_status = fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_JUMP,
        *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_FLY
    ]);
    if !is_rise_status {
        VarModule::off_flag(object, vars::common::instance::PLAT_CANCEL_LAND);
    }
    let speed_y = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    if !fighter.is_situation(*SITUATION_KIND_AIR)
    || !is_rise_status
    || speed_y <= 0.0 {
        VarModule::off_flag(object, vars::common::instance::PLAT_CANCEL_BUFFERED);
        return;
    }
    if VarModule::get_int(object, vars::common::instance::LEFT_STICK_FLICK_Y) < 3
    && fighter.left_stick_y() < fighter.get_param_float("common", "pass_stick_y") {
        VarModule::on_flag(object, vars::common::instance::PLAT_CANCEL_BUFFERED);
    }
    if !VarModule::is_flag(object, vars::common::instance::PLAT_CANCEL_BUFFERED) {
        return;
    }
    let pos = *PostureModule::pos(boma);
    let bottom_y = pos.y + VarModule::get_float(object, vars::common::instance::ECB_BOTTOM_Y_OFFSET);
    let top = Vector2f::new(pos.x, bottom_y + 0.01);
    let bottom = Vector2f::new(pos.x, bottom_y - speed_y - 0.01);
    let Some(platform_pos) = line_hit(boma, &top, &bottom, true) else { return };
    if line_hit(boma, &top, &bottom, false).is_some() {
        return;
    }
    GroundModule::clear_pass_floor(boma);
    PostureModule::set_pos(boma, &Vector3f::new(pos.x, platform_pos.y + 0.1, pos.z));
    GroundModule::attach_ground(boma, false);
    StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_GROUND), true);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
    VarModule::off_flag(object, vars::common::instance::PLAT_CANCEL_BUFFERED);
    VarModule::on_flag(object, vars::common::instance::PLAT_CANCEL_LAND);
    fighter.change_status(FIGHTER_STATUS_KIND_LANDING_LIGHT.into(), false.into());
}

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
    // claude code: no wall jump in hitlag, dealt or taken, or WALL_JUMP_LOCK_FRAMES after it. counts one over, as it goes down
    // before the frame's own checks (opff.rs, ahead of the status' main)
    let left = if general_statuses::is_hitlag(fighter.boma()) {
        VarModule::get_int(fighter.battle_object, vars::common::tuning::WALL_JUMP_LOCK_FRAMES) + 1
    } else {
        (VarModule::get_int(fighter.battle_object, vars::common::instance::WALL_JUMP_LOCK) - 1).max(0)
    };
    VarModule::set_int(fighter.battle_object, vars::common::instance::WALL_JUMP_LOCK, left);
    // claude code: a foe hit in the air by a bury is buried where the launch lands, before the landing can bounce them. vanilla's
    // BURY does the rest, and damage_frame times it
    if VarModule::is_flag(fighter.battle_object, vars::common::instance::AIR_BURY)
    && fighter.is_situation(*SITUATION_KIND_GROUND)
    && !StopModule::is_stop(fighter.module_accessor)
    && (general_statuses::damage::hit_statuses().contains(&fighter.status()) || general_statuses::damage::is_bounce_status(fighter.status())) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::AIR_BURY);
        StatusModule::change_status_force(fighter.module_accessor, *FIGHTER_STATUS_KIND_BURY, false);
        return 0.into();
    }
    let ret = original!()(fighter);
    stick_flick_counters(fighter);
    // claude code: frames since the last grounded down flick, read like a fast fall (common `dive_cont_value` and
    // `dive_flick_frame_value`). runs every frame from sys_line_system_control_fighter (opff.rs), after the flick counters
    let dive_cont_value = fighter.get_param_float("common", "dive_cont_value");
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && fighter.left_stick_y() <= dive_cont_value
    && fighter.prev_left_stick_y() > dive_cont_value
    && VarModule::get_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y) < fighter.get_param_int("common", "dive_flick_frame_value") {
        VarModule::set_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME, 0);
    } else if VarModule::get_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME) < general_statuses::air::SPENT {
        VarModule::inc_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME);
    }
    general_statuses::shield::shield_frame(fighter);
    general_statuses::damage::damage_frame(fighter);
    // claude code: held SDI's counters start over with each hitlag or bounce freeze. runs every frame from
    // sys_line_system_control_fighter (opff.rs)
    if !StopModule::is_stop(fighter.module_accessor)
    && !general_statuses::damage::is_bounce_freeze(fighter) {
        VarModule::set_int(fighter.battle_object, vars::common::instance::SDI_COUNT, 0);
        VarModule::set_int(fighter.battle_object, vars::common::instance::SDI_WAIT, 0);
    }
    // claude code: a slid-off move's scripts read the situation from the global table too, so it says
    // ground there as well (is_slide_off_air)
    if general_statuses::slide_off::is_slide_off_air(fighter.boma()) {
        fighter.global_table[globals::SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
        fighter.global_table[globals::PREV_SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
    }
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

pub fn install() {
    skyline::nro::add_hook(nro_hook);
    smashline::Agent::new("fighter")
        .on_line(Main, general_statuses::slide_off::motion_plunge)
        .on_line(Main, general_statuses::slide_off::flying_throw_plunge)
        .on_line(Main, general_statuses::slide_off::slide_off_air)
        .on_line(Main, general_statuses::slide_off::slide_off_own_status)
        .on_line(Main, pass_statuses)
        .on_line(Main, platform_cancel)
        .on_line(Main, general_statuses::grab::grab_hold)
        .on_line(Main, function_hooks::requests::arm_rotor_turbo)
        .on_line(Main, general_statuses::ground::step_dash_window)
        .on_line(Main, general_statuses::shield::parry_window)
        .on_line(Main, general_statuses::air::wall_jump_count_reset)
        .on_line(Main, general_statuses::air::wall_jump_anytime)
        .on_line(Main, general_statuses::specials::no_special_fall)
        .on_line(Main, general_statuses::specials::command_b_reverse)
        .on_line(Main, general_statuses::specials::special_fastfall)
        .on_line(Main, general_statuses::damage::non_tumble_di)
        .on_line(Main, general_statuses::damage::drift_di)
        .on_line(Main, general_statuses::damage::hitstun_z_drop)
        .on_line(Main, attack_air_fastfall_hitfall)
        .on_line(Main, general_statuses::damage::inescapable_reset)
        .on_line(Main, general_statuses::grab::offstage_meteor_reset)
        .on_line(Main, general_statuses::ground::sjr_jump_refund)
        .on_line(Main, modes::aura::aura_fighter_frame)
        .on_line(Main, mode_inputs::mode_input_frame)
        .on_line(Main, modes::monado_arts::monado_fighter_frame)
        .on_line(Main, modes::float::float_fighter_frame)
        .on_line(Main, modes::rand::rand_stats_fighter_frame)
        .on_line(Main, modes::on_hit::witch_fighter_frame)
        .on_line(Main, modes::on_hit::crit_fighter_frame)
        .on_line(Main, modes::on_hit::turbo_fighter_frame)
        .install();
}
