// super jumps: the shield button pressed during (or just before) the jump squat, and the press tracker behind them
use super::*;

// a press nothing can use anymore
const SPENT: i32 = 0xFF;

// claude code: frames since the last shield press. the grab button is left out, it can report a shield press too.
// runs every frame from sys_line_system_control_fighter (opff.rs)
pub unsafe fn shield_press_counter(fighter: &mut L2CFighterCommon) {
    if fighter.boma().is_button_trigger(Buttons::Guard | Buttons::GuardHold)
    && !fighter.boma().is_button_on(Buttons::Catch) {
        VarModule::set_int(fighter.battle_object, vars::common::instance::SHIELD_PRESS_FRAME, 0);
    } else if VarModule::get_int(fighter.battle_object, vars::common::instance::SHIELD_PRESS_FRAME) < SPENT {
        VarModule::inc_int(fighter.battle_object, vars::common::instance::SHIELD_PRESS_FRAME);
    }
}

// claude code: true = shield was pressed in the last `window` frames and nothing has used the press yet
unsafe fn is_shield_pressed(fighter: &mut L2CFighterCommon, window: i32) -> bool {
    VarModule::get_int(fighter.battle_object, vars::common::instance::SHIELD_PRESS_FRAME) < window
}

// claude code: uses the press up, so one press can't give two super jumps
unsafe fn spend_shield_press(fighter: &mut L2CFighterCommon) {
    VarModule::set_int(fighter.battle_object, vars::common::instance::SHIELD_PRESS_FRAME, SPENT);
}

// claude code: super jump input: shield pressed during JUMP_SQUAT, or up to the input buffer (common `precede`) before
// it. out of shield only a new press during the jump squat counts, since the one before it was the shield itself
unsafe fn is_super_jump_input(fighter: &mut L2CFighterCommon) -> bool {
    let boma = fighter.module_accessor;
    if !fighter.is_status(*FIGHTER_STATUS_KIND_JUMP)
    || StatusModule::prev_status_kind(boma, 0) != *FIGHTER_STATUS_KIND_JUMP_SQUAT {
        return false;
    }
    let mut window = WorkModule::get_param_int(boma, hash40("jump_squat_frame"), 0) + 1;
    if ![
        *FIGHTER_STATUS_KIND_GUARD_ON,
        *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_OFF,
        *FIGHTER_STATUS_KIND_GUARD_DAMAGE
    ].contains(&StatusModule::prev_status_kind(boma, 1)) {
        window += fighter.get_param_int("common", "precede");
    }
    is_shield_pressed(fighter, window)
}

// claude code: super jumps, set on the launch speeds as JUMP starts. full hop: twice the height, half the distance.
// short hop: half the height, twice the distance. height goes by the launch speed squared (less the half frame of
// gravity the game adds on), and airtime by its square root, so the sideways speed is corrected for the airtime
#[skyline::hook(replace = L2CFighterCommon_status_Jump_sub)]
unsafe fn status_Jump_sub_hook(fighter: &mut L2CFighterCommon, arg1: L2CValue, arg2: L2CValue) -> L2CValue {
    let ret = call_original!(fighter, arg1, arg2);
    if !is_super_jump_input(fighter) {
        return ret;
    }
    spend_shield_press(fighter);
    VarModule::on_flag(fighter.battle_object, vars::common::status::SUPER_JUMP);
    let (height, distance): (f32, f32) = if fighter.is_flag(*FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_JUMP_MINI) {
        (0.5, 2.0)
    } else {
        (2.0, 0.5)
    };
    let half_gravity = fighter.get_param_float("air_accel_y", "") * 0.5;
    let speed_x = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_CONTROL) * distance / height.sqrt();
    let speed_y = (fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_GRAVITY) - half_gravity) * height.sqrt() + half_gravity;
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, speed_x, 0.0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, speed_y);
    ret
}

// claude code: a super jump uses up every jump. held for the whole JUMP status, as the game sets the count itself when
// the fighter leaves the ground. landing, a wall jump or SJR gives them back as usual. runs every frame (opff.rs)
pub unsafe extern "C" fn super_jump_cost(fighter: &mut L2CFighterCommon) {
    if fighter.is_status(*FIGHTER_STATUS_KIND_JUMP)
    && VarModule::is_flag(fighter.battle_object, vars::common::status::SUPER_JUMP) {
        let jump_count_max = fighter.get_jump_count_max();
        fighter.set_int(jump_count_max, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    }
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
