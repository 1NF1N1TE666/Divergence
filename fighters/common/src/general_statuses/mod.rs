// general statuses: common status hooks for movement, landing, wall jumps and the modules below
use super::*;
use globals::*;

pub mod ground;
pub mod specials;
pub mod damage;
pub mod air;
pub mod grab;
pub mod shield;
pub mod slide_off;

// claude code: in hitlag, taken or dealt. StopModule only knows the kind that freezes the whole fighter; the one their own hit
// gives them can count down here instead, with their scripts still running (hdr: is_in_hitlag, dynamic/src/ext.rs)
pub unsafe fn is_hitlag(boma: &mut BattleObjectModuleAccessor) -> bool {
    StopModule::is_stop(boma) || boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_HIT_STOP_ATTACK_SUSPEND_FRAME) > 0
}

// claude code: held SDI, shared by hitstun (damage.rs) and shield (shield.rs). no mashing: holding the
// stick past common `hit_stop_delay_stick` nudges the fighter once every `hit_stop_delay_flick_frame`
// frames of hitlag, up to `hit_stop_delay_flick_max_count` nudges per hitlag. each nudge is the stick
// times `hit_stop_delay_flick_mul` times `mul` (the hit's own SDI multiplier, and the shield's
// `hit_stop_delay_guard_mul` on a shield). Some((x, y)) = nudge this frame. the counters reset whenever
// the fighter isn't in hitlag (sdi_reset)
pub unsafe fn held_sdi(fighter: &mut L2CFighterCommon, mul: f32) -> Option<(f32, f32)> {
    let wait = VarModule::get_int(fighter.battle_object, vars::common::instance::SDI_WAIT);
    if wait > 0 {
        VarModule::dec_int(fighter.battle_object, vars::common::instance::SDI_WAIT);
        return None;
    }
    let count = VarModule::get_int(fighter.battle_object, vars::common::instance::SDI_COUNT);
    if count >= fighter.get_param_int("common", "hit_stop_delay_flick_max_count") {
        return None;
    }
    let stick_x = fighter.left_stick_x();
    let stick_y = fighter.left_stick_y();
    if (stick_x * stick_x + stick_y * stick_y).sqrt() < fighter.get_param_float("common", "hit_stop_delay_stick") {
        return None;
    }
    VarModule::inc_int(fighter.battle_object, vars::common::instance::SDI_COUNT);
    let interval = fighter.get_param_int("common", "hit_stop_delay_flick_frame");
    VarModule::set_int(fighter.battle_object, vars::common::instance::SDI_WAIT, (interval - 1).max(0));
    let strength = fighter.get_param_float("common", "hit_stop_delay_flick_mul") * mul;
    Some((stick_x * strength, stick_y * strength))
}

// claude code: moves the fighter by an SDI nudge. a grounded fighter isn't pushed down into the floor
pub unsafe fn apply_sdi(fighter: &mut L2CFighterCommon, x: f32, y: f32) {
    let y = if fighter.is_situation(*SITUATION_KIND_GROUND) { y.max(0.0) } else { y };
    let mut pos = *PostureModule::pos(fighter.module_accessor);
    pos.x += x;
    pos.y += y;
    PostureModule::set_pos(fighter.module_accessor, &pos);
}

// hdr: HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = L2CFighterCommon_sub_transition_group_check_ground)]
unsafe fn sub_transition_group_check_ground(fighter: &mut L2CFighterCommon, to_squat_wait: L2CValue) -> L2CValue {
    if fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_GROUND {
        let cat2 = fighter.global_table[CMD_CAT2].get_i32();
        if cat2 & *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_HI != 0
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_APPEAL_U)
        && {
            fighter.clear_lua_stack();
            lua_args!(fighter, Hash40::new_raw(0x1daca540be));
            sv_battle_object::notify_event_msc_cmd(fighter.lua_state_agent);
            fighter.pop_lua_stack(1).get_bool()
        } {
            fighter.change_status(FIGHTER_STATUS_KIND_APPEAL.into(), false.into());
            return true.into();
        }
        if cat2 & *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_LW != 0
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_APPEAL_LW)
        && {
            fighter.clear_lua_stack();
            lua_args!(fighter, Hash40::new_raw(0x1daca540be));
            sv_battle_object::notify_event_msc_cmd(fighter.lua_state_agent);
            fighter.pop_lua_stack(1).get_bool()
        } {
            fighter.change_status(FIGHTER_STATUS_KIND_APPEAL.into(), false.into());
            return true.into();
        }
        if cat2 & (*FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_S_L | *FIGHTER_PAD_CMD_CAT2_FLAG_APPEAL_S_R) != 0
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_APPEAL_S)
        && {
            fighter.clear_lua_stack();
            lua_args!(fighter, Hash40::new_raw(0x1daca540be));
            sv_battle_object::notify_event_msc_cmd(fighter.lua_state_agent);
            fighter.pop_lua_stack(1).get_bool()
        } {
            fighter.change_status(FIGHTER_STATUS_KIND_APPEAL.into(), false.into());
            return true.into();
        }
        let cat1 = fighter.global_table[CMD_CAT1].get_i32();
        if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_TURN_DASH != 0
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_TURN_DASH) {
            fighter.change_status(FIGHTER_STATUS_KIND_TURN_DASH.into(), true.into());
            return true.into();
        }
        if cat1 & *FIGHTER_PAD_CMD_CAT1_FLAG_DASH != 0
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_DASH) {
            fighter.change_status(FIGHTER_STATUS_KIND_DASH.into(), true.into());
            return true.into();
        }
        if WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SQUAT)
        && fighter.sub_check_command_squat().get_bool() {
            let status = if to_squat_wait.get_bool() {
                FIGHTER_STATUS_KIND_SQUAT_WAIT
            }
            else {
                FIGHTER_STATUS_KIND_SQUAT
            };
            fighter.change_status(status.into(), true.into());
            return true.into();
        }

        if fighter.left_stick_x() * fighter.lr() <= fighter.get_param_float("common", "turn_stick_x")
        && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_TURN) {
            fighter.change_status(FIGHTER_STATUS_KIND_TURN.into(), true.into());
            return true.into();
        }
        if WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_WALK)
        && fighter.sub_check_command_walk().get_bool() {
            fighter.change_status(FIGHTER_STATUS_KIND_WALK.into(), true.into());
            return true.into();
        }
    }
    false.into()
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_FallSub)]
pub unsafe fn status_FallSub_hook(fighter: &mut L2CFighterCommon, arg2: L2CValue) {
    call_original!(fighter, arg2);
    let move_speed = KineticModule::get_sum_speed_x(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL) - KineticModule::get_sum_speed_x(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_GROUND) - KineticModule::get_sum_speed_x(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_EXTERN);
    if move_speed * fighter.lr() < 0.0
    && !fighter.boma().is_motion(Hash40::new("fall")) {
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("fall"), 0.0, 1.0, false, 0.0, false, false);
        fighter.off_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_RUN_FALL);
    }
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_end_pass_ground)]
pub unsafe fn end_pass_ground(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[PREV_STATUS_KIND] != FIGHTER_STATUS_KIND_DASH
    && (fighter.kind() != *FIGHTER_KIND_RYU || fighter.global_table[PREV_STATUS_KIND] != FIGHTER_RYU_STATUS_KIND_DASH_BACK)
    && (fighter.kind() != *FIGHTER_KIND_KEN || fighter.global_table[PREV_STATUS_KIND] != FIGHTER_RYU_STATUS_KIND_DASH_BACK)
    && (fighter.kind() != *FIGHTER_KIND_DOLLY || fighter.global_table[PREV_STATUS_KIND] != FIGHTER_DOLLY_STATUS_KIND_DASH_BACK)
    && (fighter.kind() != *FIGHTER_KIND_DEMON || fighter.global_table[PREV_STATUS_KIND] != FIGHTER_DEMON_STATUS_KIND_DASH_BACK) {
        fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
    }
    call_original!(fighter)
}

// claude code: platform drops play at 1.5x the speed, so they can act out of them 1.5x faster
#[skyline::hook(replace = L2CFighterCommon_status_Pass_common)]
unsafe fn status_Pass_common_hook(fighter: &mut L2CFighterCommon) {
    call_original!(fighter);
    fighter.boma().set_rate(1.5);
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_is_dive)]
pub unsafe fn sub_is_dive(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_flag(*FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_DIVE) {
        return false.into();
    }

    let fighter_kind = fighter.global_table[FIGHTER_KIND].get_i32();
    let status_kind = fighter.global_table[STATUS_KIND_INTERRUPT].get_i32();

    if [*FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
        *FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY,
    ].contains(&status_kind) {
        return false.into();
    }

    if !KineticModule::is_enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_CONTROL)
    || KineticModule::is_suspend_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_CONTROL) {
        return false.into();
    }

    let speed_y = KineticModule::get_sum_speed_y(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    if speed_y >= 0.0 {
        return false.into();
    }

    let dive_cont_value = fighter.get_param_float("common", "dive_cont_value");
    let dive_flick_frame_value = fighter.get_param_int("common", "dive_flick_frame_value");

    if fighter.left_stick_y() > dive_cont_value
    || VarModule::get_int(fighter.battle_object, vars::common::instance::LEFT_STICK_FLICK_Y) >= dive_flick_frame_value {
        return false.into();
    }

    let dive_speed_y = fighter.get_param_float("dive_speed_y", "");
    if speed_y < -dive_speed_y {
        return false.into();
    }

    if [*FIGHTER_KINETIC_TYPE_JUMP_AERIAL_MOTION,
        *FIGHTER_KINETIC_TYPE_JUMP_AERIAL_MOTION_2ND,
        *FIGHTER_KINETIC_TYPE_MOTION_AIR,
        *FIGHTER_KINETIC_TYPE_MOTION_AIR_ANGLE].contains(&KineticModule::get_kinetic_type(fighter.module_accessor))
    {
        fighter.clear_lua_stack();
        lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_MOTION);
        let speed_y = app::sv_kinetic_energy::get_speed_y(fighter.lua_state_agent);

        fighter.clear_lua_stack();
        lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, speed_y, 0.0, 0.0, 0.0);
        app::sv_kinetic_energy::reset_energy(fighter.lua_state_agent);
        
        fighter.clear_lua_stack();
        lua_args!(fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        app::sv_kinetic_energy::enable(fighter.lua_state_agent);

        KineticUtility::clear_unable_energy(*FIGHTER_KINETIC_ENERGY_ID_MOTION, fighter.module_accessor);
    }

    true.into()
}

// the counters' Exploding custom hides the fighter: its status shows them again when it ends, also if a hit ends it
pub unsafe extern "C" fn exploding_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    VisibilityModule::set_whole(fighter.module_accessor, true);
    let status = StatusModule::status_kind(fighter.module_accessor);
    smashline::original_status(End, fighter, status)(fighter)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sub_transition_group_check_ground,
            status_FallSub_hook,
            end_pass_ground,
            status_Pass_common_hook,
            sub_is_dive
        );
    }
}

// installs this file's hooks
pub fn install() {
    ground::install();
    specials::install();
    damage::install();
    air::install();
    grab::install();
    shield::install();

    skyline::nro::add_hook(nro_hook);
}
