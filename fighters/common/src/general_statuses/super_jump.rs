// super jumps: a down flick during (or just before) the jump squat, and the flick tracker behind them
use super::*;

// a flick nothing can use anymore
const SPENT: i32 = 0xFF;

// a super jump's height or distance is this many times the jump's own, and the other is divided by it
const SUPER_JUMP_MUL: f32 = 1.75;

// claude code: frames since the last grounded down flick, read like a fast fall (common `dive_cont_value` and
// `dive_flick_frame_value`). runs every frame from sys_line_system_control_fighter (opff.rs), after the flick counters
pub unsafe fn down_flick_counter(fighter: &mut L2CFighterCommon) {
    let dive_cont_value = fighter.get_param_float("common", "dive_cont_value");
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && fighter.left_stick_y() <= dive_cont_value
    && fighter.prev_left_stick_y() > dive_cont_value
    && VarModule::get_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y) < fighter.get_param_int("common", "dive_flick_frame_value") {
        VarModule::set_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME, 0);
    } else if VarModule::get_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME) < SPENT {
        VarModule::inc_int(fighter.battle_object, vars::common::instance::DOWN_FLICK_FRAME);
    }
}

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
        (1.0 / SUPER_JUMP_MUL, SUPER_JUMP_MUL)
    } else {
        (SUPER_JUMP_MUL, 1.0 / SUPER_JUMP_MUL)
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

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_Jump_sub_hook
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
