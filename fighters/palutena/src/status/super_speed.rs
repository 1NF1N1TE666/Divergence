use super::*;
use globals::*;
use config::Special;

// claude code: Super Speed (Sm4sh side custom 3). A run of its own status (config::own_status) with Sm4sh's
// motions, ported into romfs: special_s3_start (11 frames) then the special_s3 run loop (60 frames) for the
// 60-frame timer. Sm4sh had no scripts for it at all, so speeds, box, armor, effects and cancels all run here.
// Numbers: 1NF1N1TE's sheet group 14, Custom2 column (rows 17-32); damage range and cancels: SSBWiki
pub unsafe fn super_speed(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Side, *FIGHTER_STATUS_KIND_SPECIAL_S, side_special_pre as *const (), speed_main as *const (), speed_end as *const ());
}

// ground: stops at ledges (wiki); air: STOP energy for x, Sm4sh's gravity for the downward arc
unsafe fn set_physics(fighter: &mut L2CFighterCommon, vy: f32) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP} else {*GROUND_CORRECT_KIND_AIR}));
    let vx = VarModule::get_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED) * PostureModule::lr(boma);
    stop_energy(fighter, vx, vy, 0.0, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_GRAVITY), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_FALL));
}

// run over: hitboxes and run effects off
unsafe fn run_off(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    AttackModule::clear_all(boma);
    DamageModule::reset_no_reaction_mode_status(boma);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("sys_attack_speedline"), false, false);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("sys_run_smoke"), false, false);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
}

// status main: run setup for the situation, then the loop
unsafe extern "C" fn speed_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    if VarModule::get_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN) > 0 {
        wait_or_fall(fighter);
        return 0.into();
    }
    VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, if ground {0.0} else {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_MIN)});
    VarModule::set_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN, VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_COOLDOWN));
    MotionModule::change_motion(boma, Hash40::new("special_s3_start"), 0.0, 1.0, false, 0.0, false, false);
    set_physics(fighter, if ground {0.0} else {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_SPEED_Y)});
    DamageModule::set_no_reaction_mode_status(boma, DamageNoReactionMode { _address: *DAMAGE_NO_REACTION_MODE_REACTION_VALUE as u8 }, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ARMOR), -1.0, -1);
    macros::EFFECT(fighter, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light_trace"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    EffectModule::enable_sync_init_pos_last(boma);
    macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 21, -2, 0, -80, 0, 1, true, 0.7);
    macros::PLAY_SE(fighter, Hash40::new("se_palutena_special_s3_01"));
    super::super::sm4sh_voice(fighter, super::super::VOICE_S3);
    fighter.sub_shift_status_main(L2CValue::Ptr(speed_main_loop as *const () as _))
}

// wiki: jump, dash attack, grab and sidestep cancel the run; special ends it
unsafe fn cancel(fighter: &mut L2CFighterCommon) -> bool {
    let boma = fighter.module_accessor;
    let cat = ControlModule::get_command_flag_cat(boma, 0);
    let ground = grounded(fighter);
    let next = if cat & (*FIGHTER_PAD_CMD_CAT1_FLAG_JUMP_BUTTON | *FIGHTER_PAD_CMD_CAT1_FLAG_JUMP) != 0 {
        if ground {
            Some(*FIGHTER_STATUS_KIND_JUMP_SQUAT)
        } else if WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT) < WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX) {
            Some(*FIGHTER_STATUS_KIND_JUMP_AERIAL)
        } else {
            None
        }
    } else if !ground {
        None
    } else if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_CATCH != 0 {
        Some(*FIGHTER_STATUS_KIND_CATCH_DASH)
    } else if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_N != 0 {
        Some(*FIGHTER_STATUS_KIND_ATTACK_DASH)
    } else if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_ESCAPE != 0 {
        Some(*FIGHTER_STATUS_KIND_ESCAPE)
    } else {
        None
    };
    match next {
        Some(status) => {
            if status == *FIGHTER_STATUS_KIND_JUMP_SQUAT || status == *FIGHTER_STATUS_KIND_JUMP_AERIAL {
                let carry = VarModule::get_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED) * PostureModule::lr(boma);
                VarModule::set_float(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_CARRY, carry);
            }
            fighter.change_status(status.into(), true.into());
            true
        }
        None => false
    }
}

// status main loop: the run, its cancels and its end
unsafe extern "C" fn speed_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    if is_situation_changed(boma) {
        let (_, vy) = speed(fighter);
        set_physics(fighter, if ground {0.0} else {vy});
    }
    let t = count_frame(fighter);
    if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) + VarModule::get_int(fighter.battle_object, vars::palutena::tuning::TIMER) || (t > VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_SPECIAL)) {
        // run over: wait or fall, keeping the run's speed
        {
            let boma = fighter.module_accessor;
            let (vx, vy) = speed(fighter);
            run_off(fighter);
            macros::EFFECT(fighter, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
            if grounded(fighter) {
                macros::FOOT_EFFECT(fighter, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 0, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
                let super_speed_end_mul_x = VarModule::get_float(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_END_MUL_X);
                sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, vx * super_speed_end_mul_x, 0.0);
                fighter.change_status(FIGHTER_STATUS_KIND_RUN_BRAKE.into(), false.into());
            } else {
                macros::EFFECT(fighter, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
                KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
                let super_speed_end_mul_x = VarModule::get_float(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_END_MUL_X);
                sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vx * super_speed_end_mul_x, 0.0);
                let super_speed_end_mul_y = VarModule::get_float(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_END_MUL_Y);
                sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, vy * super_speed_end_mul_y);
                fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
            }
        }
        return 0.into();
    }
    if t > VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) && cancel(fighter) {
        return 0.into();
    }
    if t == VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) {
        MotionModule::change_motion(boma, Hash40::new("special_s3"), 0.0, 1.0, false, 0.0, false, false);
    }
    let (accel, max) = if ground {(VarModule::get_float(fighter.battle_object, vars::palutena::tuning::GROUND_ACCEL), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::GROUND_MAX))} else {(VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_ACCEL), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::AIR_MAX))};
    let speed_x = (VarModule::get_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED) + accel).min(max);
    VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, speed_x);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, speed_x * PostureModule::lr(boma), 0.0);
    if t > VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) {
        // wiki: 1% at the start to 11%, knockback rising with it; full after Sm4sh's 42 frames (sheet row 28)
        let power = (t - VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START)).min(VarModule::get_int(fighter.battle_object, vars::palutena::tuning::FULL_POWER)) as f32 / VarModule::get_int(fighter.battle_object, vars::palutena::tuning::FULL_POWER) as f32;
        let damage = 1.0 + 10.0 * power;
        macros::ATTACK(fighter, 0, 0, Hash40::new("top"), damage, 45, 60, 0, 30, 5.0, 0.0, 9.0, 2.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    // claude code: run trail = white-blue speed lines (Sm4sh screenshot: light streaks behind her). The blue hip/top glows
    // read as blue circles. sys_attack_speedline lives 4 frames: respawned every 4
    if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) && (t - VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START)) % 4 == 0 {
        macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, -5, 0, 180, 0, 1.3, true);
        macros::LAST_EFFECT_SET_COLOR(fighter, 0.35, 0.7, 1.0);
    }
    if t > VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) && (t - VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START)) % 4 == 2 {
        macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, -4, 0, 180, 0, 1.0, true);
        macros::LAST_EFFECT_SET_COLOR(fighter, 0.35, 0.7, 1.0);
    }
    // claude code: run start burst (cloud behind her) and the body trail: the wand trace moved from the wand to her hip
    if t == VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
        macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 6, -5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light_trace"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1.6, true);
        EffectModule::enable_sync_init_pos_last(boma);
        macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 21, -2, 0, -80, 0, 1, true, 0.7);
    }
    // claude code: ground dust behind her feet (Sm4sh screenshot: a puff at the start, dust in her wake)
    if ground && t == VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) {
        macros::FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, -4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    if ground && t > VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START) && (t - VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SUPER_SPEED_START)) % 8 == 0 {
        macros::FOOT_EFFECT(fighter, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, -6, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    0.into()
}

// status end: run effects and hitboxes off
unsafe extern "C" fn speed_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    run_off(fighter);
    0.into()
}

// a training reset or a new match: run ready at once
pub unsafe fn reset(fighter: &mut L2CFighterCommon) {
    VarModule::set_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN, 0);
    VarModule::set_float(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_CARRY, 0.0);
}

// every frame: the 230-frame wait before the next run (sheet row 24); when it's over, Sm4sh's ready alarm
// (DashAlarm: glow + star) as palutena_escape_twinkle
pub unsafe extern "C" fn cooldown(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let carry = VarModule::get_float(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_CARRY);
    if carry != 0.0 {
        // the jump out of the run keeps the run's speed (SSBWiki: jump-cancelled Super Speed = "huge
        // horizontal recovery"). The run speed (up to 3.2 ground / 3.8 air, far over her jump speed cap) goes into CONTROL
        // energy on the jump's first settled frame, and the engine's air brake bleeds it off from there; aerials keep it.
        // Jump-cancelled attacks (up smash out of jump squat) drop it, as Sm4sh 1.0.6 did. Sm4sh's run is MSC code with
        // indirect param reads, so the carry is modelled on the wiki and the sheet's speeds, not copied from its bytecode
        {
            let boma = fighter.module_accessor;
            let status = StatusModule::status_kind(boma);
            if status != *FIGHTER_STATUS_KIND_SPECIAL_S && status != *FIGHTER_STATUS_KIND_JUMP_SQUAT && !StatusModule::is_changing(boma) {
                if status == *FIGHTER_STATUS_KIND_JUMP || status == *FIGHTER_STATUS_KIND_JUMP_AERIAL {
                    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, carry, 0.0);
                }
                VarModule::set_float(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_CARRY, 0.0);
            }
        }
    }
    if VarModule::get_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN) <= 0 {
        return;
    }
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_SPECIAL_S && VarModule::get_int(fighter.battle_object, vars::palutena::status::SPECIAL_FRAME) > 0 {
        return;
    }
    VarModule::dec_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN);
    if VarModule::get_int(fighter.battle_object, vars::palutena::instance::SUPER_SPEED_COOLDOWN) == 0 && config::has_customs(boma) {
        macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_escape_twinkle"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1, true);
    }
}
