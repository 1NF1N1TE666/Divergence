// double jump cancels: aerials and other air statuses keep the double jump's rise while they start
use super::*;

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

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sub_attack_air_inherit_jump_aerial_motion_uniq_process_init,
            sub_attack_air_inherit_jump_aerial_motion_uniq_process_exec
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
}
