// air specials: turnarounds and B-reverses on every special, free drift and fast falls in the specials that
// only stall
use super::*;

// claude code: motion input specials. each one is its fighter's own status, so the generic SPECIAL_* kinds miss them
unsafe fn is_command_special(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    let kind = boma.kind();
    if kind == *FIGHTER_KIND_RYU || kind == *FIGHTER_KIND_KEN {
        return [
            *FIGHTER_RYU_STATUS_KIND_SPECIAL_N_COMMAND,
            *FIGHTER_RYU_STATUS_KIND_SPECIAL_N2_COMMAND,
            *FIGHTER_RYU_STATUS_KIND_SPECIAL_S_COMMAND,
            *FIGHTER_RYU_STATUS_KIND_SPECIAL_HI_COMMAND
        ].contains(&status_kind);
    }
    if kind == *FIGHTER_KIND_DOLLY {
        return [
            *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_S_COMMAND,
            *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_B_COMMAND,
            *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_HI_COMMAND,
            *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_LW_COMMAND,
            *FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL,
            *FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL2
        ].contains(&status_kind);
    }
    if kind == *FIGHTER_KIND_KIRBY {
        return [
            *FIGHTER_KIRBY_STATUS_KIND_RYU_SPECIAL_N_COMMAND,
            *FIGHTER_KIRBY_STATUS_KIND_RYU_SPECIAL_N2_COMMAND,
            *FIGHTER_KIRBY_STATUS_KIND_KEN_SPECIAL_N_COMMAND,
            *FIGHTER_KIRBY_STATUS_KIND_KEN_SPECIAL_N2_COMMAND
        ].contains(&status_kind);
    }
    false
}

// claude code: the opening of a special: the generic statuses and the own status one hands over to on its first frame
unsafe fn is_special_opening(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    function_hooks::lua_bind_hook::special_used_flag(status_kind).is_some()
        || (status_kind >= *FIGHTER_STATUS_KIND_SPECIAL_N
            && status_kind == VarModule::get_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND))
}

// claude code: turnaround and B-reverse on every air special, done by the game itself. a status with the START_TURN
// attribute turns to the stick as it starts (0x62e490), then for common `status_start_turn_frame` frames
// (STATUS_START_TURN_FRAME) the stick held back past `status_start_turn_stick_x` turns the fighter and their speed
// around (0x68f410, called by the fighter's frame update at 0x614ab0). most specials have the attribute, this gives
// it to the rest
#[skyline::hook(replace = FighterStatusModuleImpl::set_fighter_status_data)]
unsafe fn special_start_turn(boma: &mut BattleObjectModuleAccessor, arg2: bool, treaded_kind: i32, arg4: bool, arg5: bool, arg6: bool, log_mask: u64, status_attr: u32, power_up_bit: u32, arg10: u32) {
    let mut status_attr = status_attr;
    // claude code: no footstools on the special fall landing, so they can't loop (footstool.rs)
    let mut treaded_kind = treaded_kind;
    if boma.is_fighter() && boma.is_status(*FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL) {
        treaded_kind = *FIGHTER_TREADED_KIND_DISABLE;
    }
    if boma.is_fighter()
    && boma.is_situation(*SITUATION_KIND_AIR)
    && VarModule::has_var_module(boma.object()) {
        let status_kind = StatusModule::status_kind(boma);
        if is_special_opening(boma, status_kind) {
            status_attr |= *FIGHTER_STATUS_ATTR_START_TURN as u32;
        }
    }
    original!()(boma, arg2, treaded_kind, arg4, arg5, arg6, log_mask, status_attr, power_up_bit, arg10)
}

// claude code: a motion input special was asked for (lua_bind_hook.rs, the status request filter): its B-reverse
// window opens if it's in the air
pub unsafe fn note_start(boma: &mut BattleObjectModuleAccessor, status_kind: i32) {
    if !is_command_special(boma, status_kind) {
        return;
    }
    let window = if boma.is_situation(*SITUATION_KIND_AIR) { boma.get_param_int("common", "status_start_turn_frame") } else { 0 };
    VarModule::set_int(boma.object(), vars::common::instance::SPECIAL_TURN_FRAME, window);
}

// claude code: B-reverses on motion input specials. their input can end with the stick back (Tatsumaki), which
// START_TURN would take for a turn, so the game's own window only opens once the stick has left back
pub unsafe extern "C" fn command_b_reverse(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let frames_left = VarModule::get_int(object, vars::common::instance::SPECIAL_TURN_FRAME);
    if frames_left <= 0
    || StatusModule::is_changing(fighter.module_accessor)
    || StopModule::is_stop(fighter.module_accessor) {
        return;
    }
    VarModule::set_int(object, vars::common::instance::SPECIAL_TURN_FRAME, frames_left - 1);
    let status_kind = fighter.status();
    if !is_command_special(fighter.boma(), status_kind)
    || !fighter.is_situation(*SITUATION_KIND_AIR)
    || fighter.left_stick_x() * fighter.lr() <= -fighter.get_param_float("common", "status_start_turn_stick_x") {
        return;
    }
    fighter.set_int(frames_left, *FIGHTER_INSTANCE_WORK_ID_INT_STATUS_START_TURN_FRAME);
    VarModule::set_int(object, vars::common::instance::SPECIAL_TURN_FRAME, 0);
}

// claude code: free fall. a special that asks for AIR_STOP or AIR_BRAKE gets FALL instead, until it moves the fighter
// itself: its first edit to their speed, gravity or brake gives it back the kinetic type it asked for
// (own_movement), and it keeps that for the rest of the status. specials and every fighter's own statuses sit at
// SPECIAL_N and up; Final Smashes are left alone
pub unsafe fn free_fall_kinetic(boma: &mut BattleObjectModuleAccessor, kinetic_type: i32) -> i32 {
    if !boma.is_fighter()
    || kinetic_type == *FIGHTER_KINETIC_TYPE_NONE
    || !VarModule::has_var_module(boma.object()) {
        return kinetic_type;
    }
    let object = boma.object() as *mut BattleObject;
    let is_free_fall = [*FIGHTER_KINETIC_TYPE_AIR_STOP, *FIGHTER_KINETIC_TYPE_AIR_BRAKE].contains(&kinetic_type)
        && StatusModule::status_kind(boma) >= *FIGHTER_STATUS_KIND_SPECIAL_N
        && !boma.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL)
        && !VarModule::is_flag(object, vars::common::status::SPECIAL_OWN_MOVEMENT);
    VarModule::set_flag(object, vars::common::status::SPECIAL_FREE_FALL, is_free_fall);
    if !is_free_fall {
        return kinetic_type;
    }
    VarModule::set_int(object, vars::common::status::SPECIAL_KINETIC, kinetic_type);
    // speed over the air speed cap is kept, as out of a jump
    boma.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
    *FIGHTER_KINETIC_TYPE_FALL
}

// claude code: a script is about to edit a fighter's movement: a special in free fall gets its own kinetic type back first
unsafe fn own_movement(boma: *mut BattleObjectModuleAccessor) {
    if boma.is_null() {
        return;
    }
    let boma = &mut *boma;
    if !boma.is_fighter()
    || !VarModule::has_var_module(boma.object())
    || StatusModule::status_kind(boma) < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return;
    }
    let object = boma.object() as *mut BattleObject;
    VarModule::on_flag(object, vars::common::status::SPECIAL_OWN_MOVEMENT);
    if VarModule::is_flag(object, vars::common::status::SPECIAL_FREE_FALL) {
        VarModule::off_flag(object, vars::common::status::SPECIAL_FREE_FALL);
        KineticModule::change_kinetic(boma, VarModule::get_int(object, vars::common::status::SPECIAL_KINETIC));
    }
}

// claude code: fast falls in the free fall specials. the flick has to come after the status started, so the down of
// a down special isn't one
pub unsafe extern "C" fn special_fastfall(fighter: &mut L2CFighterCommon) {
    if !VarModule::is_flag(fighter.battle_object, vars::common::status::SPECIAL_FREE_FALL)
    || !fighter.is_situation(*SITUATION_KIND_AIR)
    || StatusModule::is_changing(fighter.module_accessor)
    || StopModule::is_stop(fighter.module_accessor)
    || VarModule::get_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y) + 1 >= fighter.boma().status_frame() {
        return;
    }
    // the dive isn't the move's own movement, so free fall stays on
    VarModule::off_flag(fighter.battle_object, vars::common::status::SPECIAL_FREE_FALL);
    fighter.sub_air_check_dive();
    VarModule::on_flag(fighter.battle_object, vars::common::status::SPECIAL_FREE_FALL);
    VarModule::off_flag(fighter.battle_object, vars::common::status::SPECIAL_OWN_MOVEMENT);
}

// claude code: the script calls that edit a fighter's movement, each one reported to own_movement first
#[skyline::hook(replace = app::sv_kinetic_energy::set_speed)]
unsafe fn special_movement_set_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::add_speed)]
unsafe fn special_movement_add_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::mul_speed)]
unsafe fn special_movement_mul_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::clear_speed)]
unsafe fn special_movement_clear_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::set_accel)]
unsafe fn special_movement_set_accel(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::mul_accel)]
unsafe fn special_movement_mul_accel(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::set_brake)]
unsafe fn special_movement_set_brake(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::set_stable_speed)]
unsafe fn special_movement_set_stable_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::set_limit_speed)]
unsafe fn special_movement_set_limit_speed(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::reset_energy)]
unsafe fn special_movement_reset_energy(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::controller_set_accel_x_add)]
unsafe fn special_movement_controller_set_accel_x_add(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::controller_set_accel_x_mul)]
unsafe fn special_movement_controller_set_accel_x_mul(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::enable)]
unsafe fn special_movement_enable(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::unable)]
unsafe fn special_movement_unable(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = app::sv_kinetic_energy::suspend)]
unsafe fn special_movement_suspend(lua_state: u64) {
    own_movement(sv_system::battle_object_module_accessor(lua_state));
    original!()(lua_state)
}

#[skyline::hook(replace = KineticModule::add_speed)]
unsafe fn special_movement_module_add_speed(boma: *mut BattleObjectModuleAccessor, speed: *const Vector3f) -> u64 {
    own_movement(boma);
    original!()(boma, speed)
}

#[skyline::hook(replace = KineticModule::mul_speed)]
unsafe fn special_movement_module_mul_speed(boma: *mut BattleObjectModuleAccessor, mul: *const Vector3f, energy: i32) -> u64 {
    own_movement(boma);
    original!()(boma, mul, energy)
}

#[skyline::hook(replace = KineticModule::unable_energy)]
unsafe fn special_movement_module_unable_energy(boma: *mut BattleObjectModuleAccessor, energy: i32) -> u64 {
    own_movement(boma);
    original!()(boma, energy)
}

#[skyline::hook(replace = KineticModule::suspend_energy)]
unsafe fn special_movement_module_suspend_energy(boma: *mut BattleObjectModuleAccessor, energy: i32) -> u64 {
    own_movement(boma);
    original!()(boma, energy)
}

#[skyline::hook(replace = KineticModule::clear_speed_all)]
unsafe fn special_movement_module_clear_speed_all(boma: *mut BattleObjectModuleAccessor) -> u64 {
    own_movement(boma);
    original!()(boma)
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        special_start_turn,
        special_movement_set_speed,
        special_movement_add_speed,
        special_movement_mul_speed,
        special_movement_clear_speed,
        special_movement_set_accel,
        special_movement_mul_accel,
        special_movement_set_brake,
        special_movement_set_stable_speed,
        special_movement_set_limit_speed,
        special_movement_reset_energy,
        special_movement_controller_set_accel_x_add,
        special_movement_controller_set_accel_x_mul,
        special_movement_enable,
        special_movement_unable,
        special_movement_suspend,
        special_movement_module_add_speed,
        special_movement_module_mul_speed,
        special_movement_module_unable_energy,
        special_movement_module_suspend_energy,
        special_movement_module_clear_speed_all
    );
}
