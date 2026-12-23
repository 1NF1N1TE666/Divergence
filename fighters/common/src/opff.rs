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
    let ret = original!()(fighter);
    stick_flick_counters(fighter);
    general_statuses::super_jump::down_flick_counter(fighter);
    general_statuses::shield::parry_reward(fighter);
    general_statuses::damage::bounce_collision(fighter);
    general_statuses::damage::ground_meteor_rebound(fighter);
    general_statuses::damage::record_launch_speed(fighter);
    general_statuses::down::forced_down(fighter);
    general_statuses::sdi_reset(fighter);
    general_statuses::shield::shield_respawn(fighter);
    general_statuses::shield::inner_shield(fighter);
    general_statuses::slide_off::slide_off_ground_globals(fighter);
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
        .on_line(Main, general_statuses::slide_off::slide_off_air)
        .on_line(Main, general_statuses::slide_off::slide_off_own_status)
        .on_line(Main, pass_statuses)
        .on_line(Main, platform_cancel)
        .on_line(Main, general_statuses::grab::grab_hold)
        .on_line(Main, function_hooks::turbo::arm_rotor_turbo)
        .on_line(Main, general_statuses::walk_dash_run_turn::step_dash_window)
        .on_line(Main, general_statuses::shield::parry_window)
        .on_line(Main, general_statuses::walljump::wall_jump_count_reset)
        .on_line(Main, general_statuses::walljump::wall_jump_anytime)
        .on_line(Main, general_statuses::special_lock::no_special_fall)
        .on_line(Main, general_statuses::air_specials::command_b_reverse)
        .on_line(Main, general_statuses::air_specials::special_fastfall)
        .on_line(Main, general_statuses::damage::non_tumble_di)
        .on_line(Main, general_statuses::damage::drift_di)
        .on_line(Main, general_statuses::damage::hitstun_z_drop)
        .on_line(Main, attack_air_fastfall_hitfall)
        .on_line(Main, general_statuses::damage::inescapable_reset)
        .on_line(Main, general_statuses::landing::sjr_jump_refund)
        .on_line(Main, general_statuses::super_jump::super_jump_cost)
        .on_line(Main, modes::aura::aura_fighter_frame)
        .on_line(Main, mode_inputs::mode_input_frame)
        .on_line(Main, modes::monado_arts::monado_fighter_frame)
        .on_line(Main, modes::monado_arts::perma_arts_frame)
        .on_line(Main, modes::hero_installs::perma_installs_frame)
        .on_line(Main, modes::deep_breathing::perma_breathing_frame)
        .on_line(Main, modes::slots_frame)
        .on_line(Main, modes::float::float_fighter_frame)
        .on_line(Main, modes::rand_stats::rand_stats_fighter_frame)
        .on_line(Main, modes::witch_time::witch_fighter_frame)
        .on_line(Main, modes::crit::crit_fighter_frame)
        .on_line(Main, modes::turbo::turbo_fighter_frame)
        .install();
}
