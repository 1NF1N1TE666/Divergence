// special moves: air movement and fastfall, one use per airtime, the ones refused
use super::*;

// air specials: turnarounds and B-reverses on every special, free drift and fast falls in the specials that
// only stall

// claude code: motion input specials. each one is its fighter's own status, so the generic SPECIAL_* kinds miss them
pub unsafe fn is_command_special(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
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

// claude code: turnaround and B-reverse on every air special, done by the game itself. a status with the START_TURN
// attribute turns to the stick as it starts (0x62e490), then for common `status_start_turn_frame` frames
// (STATUS_START_TURN_FRAME) the stick held back past `status_start_turn_stick_x` turns the fighter and their speed
// around (0x68f410, called by the fighter's frame update at 0x614ab0). most specials have the attribute, this gives
// it to the rest
#[skyline::hook(replace = FighterStatusModuleImpl::set_fighter_status_data)]
unsafe fn special_start_turn(boma: &mut BattleObjectModuleAccessor, arg2: bool, treaded_kind: i32, arg4: bool, arg5: bool, arg6: bool, log_mask: u64, status_attr: u32, power_up_bit: u32, arg10: u32) {
    let mut status_attr = status_attr;
    if boma.is_fighter()
    && boma.is_situation(*SITUATION_KIND_AIR)
    && VarModule::has_var_module(boma.object()) {
        let status_kind = StatusModule::status_kind(boma);
        // the opening of a special: the generic statuses and the own status one hands over to on its first frame
        if special_used_flag(status_kind).is_some()
            || (status_kind >= *FIGHTER_STATUS_KIND_SPECIAL_N
                && status_kind == VarModule::get_int(boma.object(), vars::common::instance::SPECIAL_SPLIT_KIND)) {
            status_attr |= *FIGHTER_STATUS_ATTR_START_TURN as u32;
        }
    }
    original!()(boma, arg2, treaded_kind, arg4, arg5, arg6, log_mask, status_attr, power_up_bit, arg10)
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
macro_rules! script_movement_hooks {
    ($($hook:ident => $call:ident),+) => {$(
        #[skyline::hook(replace = app::sv_kinetic_energy::$call)]
        unsafe fn $hook(lua_state: u64) {
            own_movement(sv_system::battle_object_module_accessor(lua_state));
            original!()(lua_state)
        }
    )+};
}

script_movement_hooks!(
    special_movement_set_speed => set_speed,
    special_movement_add_speed => add_speed,
    special_movement_mul_speed => mul_speed,
    special_movement_clear_speed => clear_speed,
    special_movement_set_accel => set_accel,
    special_movement_mul_accel => mul_accel,
    special_movement_set_brake => set_brake,
    special_movement_set_stable_speed => set_stable_speed,
    special_movement_set_limit_speed => set_limit_speed,
    special_movement_reset_energy => reset_energy,
    special_movement_controller_set_accel_x_add => controller_set_accel_x_add,
    special_movement_controller_set_accel_x_mul => controller_set_accel_x_mul,
    special_movement_enable => enable,
    special_movement_unable => unable,
    special_movement_suspend => suspend
);

// the same for the module calls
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

// claude code: no special fall. a move that would end in special fall just falls, and its special is locked until landing or
// getting hit. status requests go through function_hooks/requests.rs

// claude code: universal no special fall (made from HDR's per-move edits, which swap a move's
// FALL_SPECIAL for FALL and lock it until landing or getting hit). the "used this airtime" flag for a
// generic special status, if it is one
pub unsafe fn special_used_flag(status_kind: i32) -> Option<i32> {
    if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N { Some(vars::common::instance::SPECIAL_N_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S { Some(vars::common::instance::SPECIAL_S_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI { Some(vars::common::instance::SPECIAL_HI_USED) }
    else if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW { Some(vars::common::instance::SPECIAL_LW_USED) }
    else { None }
}

// claude code: all four "used this airtime" flags
pub unsafe fn special_used_flags() -> [i32; 4] {
    [
        vars::common::instance::SPECIAL_N_USED,
        vars::common::instance::SPECIAL_S_USED,
        vars::common::instance::SPECIAL_HI_USED,
        vars::common::instance::SPECIAL_LW_USED,
    ]
}

// claude code: locks the special this fall came from (LAST_SPECIAL_KIND), or all four if it's unknown
pub unsafe fn lock_last_special(boma: &mut BattleObjectModuleAccessor) {
    let last = VarModule::get_int(boma.object(), vars::common::instance::LAST_SPECIAL_KIND);
    match special_used_flag(last) {
        Some(flag) => VarModule::on_flag(boma.object(), flag),
        None => for flag in special_used_flags() { VarModule::on_flag(boma.object(), flag); }
    }
}

// claude code: per-frame side of the universal no special fall (function_hooks/requests.rs).
// Backs up the hooks (remembers specials, turns any leftover FALL_SPECIAL into FALL) and gives
// specials back on landing, getting hit or dying
pub unsafe extern "C" fn no_special_fall(fighter: &mut L2CFighterCommon) {
    let status_kind = fighter.status();

    if special_used_flag(status_kind).is_some() {
        VarModule::set_int(fighter.battle_object, vars::common::instance::LAST_SPECIAL_KIND, status_kind);
    }

    if status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL {
        lock_last_special(fighter.boma());
        fighter.change_status_req(*FIGHTER_STATUS_KIND_FALL, false);
        return;
    }

    let is_hit_or_dead = fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL,
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH
    ]);
    let is_landed = !fighter.is_situation(*SITUATION_KIND_AIR);
    if is_landed || is_hit_or_dead {
        for flag in special_used_flags() {
            VarModule::off_flag(fighter.battle_object, flag);
        }
        // landing, getting hit or dying (requests.rs no_special_fall): the fighter's own locks are back in charge
        let object: *mut BattleObject = fighter.battle_object;
        for (air_used, refreshed, _) in air::SPECIALS {
            VarModule::off_flag(object, air_used);
            VarModule::off_flag(object, refreshed);
        }
    }
    if is_hit_or_dead
    || (fighter.is_situation(*SITUATION_KIND_GROUND) && status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N) {
        VarModule::set_int(fighter.battle_object, vars::common::instance::LAST_SPECIAL_KIND, 0);
    }
}

// the generic special status a transition term starts, if it is a special's
pub unsafe fn special_of_term(term: i32) -> Option<i32> {
    if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N_COMMAND, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N2_COMMAND].contains(&term) {
        Some(*FIGHTER_STATUS_KIND_SPECIAL_N)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S_COMMAND].contains(&term) {
        Some(*FIGHTER_STATUS_KIND_SPECIAL_S)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI_COMMAND].contains(&term) {
        Some(*FIGHTER_STATUS_KIND_SPECIAL_HI)
    } else if [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW_COMMAND].contains(&term) {
        Some(*FIGHTER_STATUS_KIND_SPECIAL_LW)
    } else {
        None
    }
}

// claude code: true when `term` would start a special that is locked this airtime. the per-frame
// `no_special_fall` gives specials back on landing, getting hit or dying
pub unsafe fn is_special_term_locked(boma: &mut BattleObjectModuleAccessor, term: i32) -> bool {
    let Some(special) = special_of_term(term) else { return false };
    special_used_flag(special).map_or(false, |flag| VarModule::is_flag(boma.object(), flag))
}

// specials a fighter loses while an edit keeps on for good what the special is for, or takes it away for good. the input
// is refused before the move starts: its transition term reads as off (function_hooks/requests.rs), so the status that
// would take it carries on, and a request that comes another way is dropped (filter_status_request,
// function_hooks/requests.rs)

extern "C" {
    #[link_name = "_ZN3app25FighterSpecializer_Pickel13is_find_tableERNS_26BattleObjectModuleAccessorE"]
    fn is_find_table(boma: *mut BattleObjectModuleAccessor) -> bool;
}

// the refused specials, by generic special status and fighter. a new one is one more line here
pub unsafe fn is_special_refused(boma: &mut BattleObjectModuleAccessor, special: i32) -> bool {
    let kind = boma.kind();
    if special == *FIGHTER_STATUS_KIND_SPECIAL_N {
        if kind == *FIGHTER_KIND_INKLING {
            return boma.is_situation(*SITUATION_KIND_GROUND)
                && (boma.is_button_on(Buttons::Guard) || boma.get_float(*FIGHTER_INKLING_INSTANCE_WORK_ID_FLOAT_INK) <= 0.0)
                && (config::has_edit(boma, "perma_ink") || config::has_edit(boma, "no_ink"));
        }
        if kind == *FIGHTER_KIND_PICKEL { return is_mining(boma) && config::has_edit(boma, "perma_materials"); }
    } else if special == *FIGHTER_STATUS_KIND_SPECIAL_LW {
        if kind == *FIGHTER_KIND_CLOUD { return config::has_lone_edit(boma, "no_limit", "perma_limit"); }
        if kind == *FIGHTER_KIND_JACK { return config::has_lone_edit(boma, "no_arsene", "perma_arsene"); }
        if [*FIGHTER_KIND_PZENIGAME, *FIGHTER_KIND_PFUSHIGISOU, *FIGHTER_KIND_PLIZARDON].contains(&kind) { return config::has_edit(boma, "mon_lock"); }
    }
    false
}

// true when Steve's neutral special would mine, by the checks of SpecialN's pre status: on the ground, not putting a new table
// down (shield held) and with no table to craft at. a table with nothing to craft is left to mining_request
unsafe fn is_mining(boma: &mut BattleObjectModuleAccessor) -> bool {
    if !boma.is_situation(*SITUATION_KIND_GROUND) {
        return false;
    }
    let is_new_table = boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_TABLE_RECREATE_FRAME) == 0 && boma.is_button_on(Buttons::Guard);
    let is_crafting = boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_DISABLE_CRAFT_FRAME) <= 0 && is_find_table(boma);
    !is_new_table && !is_crafting
}

// Steve's mining statuses (SPECIAL_N1) become WAIT or FALL with perma_materials. SpecialN's pre status picks them, and so do his
// block statuses (SPECIAL_N3) when the button is still held on the ground or with no more blocks to place
pub unsafe fn mining_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> i32 {
    if boma.kind() != *FIGHTER_KIND_PICKEL
    || ![
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WAIT,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WALK,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WALK_BACK,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP_SQUAT,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP_AERIAL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_FALL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_FALL_AERIAL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_LANDING,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_LANDING_LIGHT
    ].contains(&status_kind)
    || !config::has_edit(boma, "perma_materials") {
        return status_kind;
    }
    if boma.is_situation(*SITUATION_KIND_GROUND) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL }
}

// for every status request: None = refuse it, Some(kind) = change into kind
pub unsafe fn special_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return Some(status_kind);
    }
    if is_special_refused(boma, status_kind) {
        return None;
    }
    // Inkling's shield asks for the refill every frame special is held, and goes on as a shield when it's refused
    if boma.kind() == *FIGHTER_KIND_INKLING
    && status_kind == *FIGHTER_INKLING_STATUS_KIND_CHARGE_INK_START
    && (config::has_edit(boma, "perma_ink") || config::has_edit(boma, "no_ink")) {
        return None;
    }
    Some(mining_request(boma, status_kind))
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
