use super::*;
use globals::*;
use config::Special;

// claude code: Angelic Missile (Sm4sh side custom 2). Ultimate has no such move, so side special is a status of
// its own (config::own_status) playing Sm4sh's motions, ported into romfs: special_s2_start (27 frames,
// its Trans carries her 11.5 forward), the special_s2 spin (26 frames, looped at Sm4sh's rate 0.7) for the
// 26-frame flight, then special_s2_end (50 frames). Speeds are Sm4sh's (sheet group 14, Custom1 column, rows 5-16)
pub unsafe fn angelic_missile(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Side, *FIGHTER_STATUS_KIND_SPECIAL_S, side_special_pre as *const (), missile_main as *const (), missile_end as *const ());
}

// the move's phases
const PHASE_START: i32 = 0;
const PHASE_FLIGHT: i32 = 1;
const PHASE_END: i32 = 2;

// the phase's motion, ground handling and speeds for the situation. inherit: keep the frame and the speed
// (landing or walking off mid-move); otherwise the phase starts with (vx, vy)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let phase = phase(fighter);
    let (motion, rate) = match (phase, ground) {
        (PHASE_START, true) => ("special_s2_start", 1.0),
        (PHASE_FLIGHT, true) => ("special_s2", VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLIGHT_RATE)),
        (PHASE_END, true) => ("special_s2_end", 1.0),
        (PHASE_START, false) => ("special_air_s2_start", 1.0),
        (PHASE_FLIGHT, false) => ("special_air_s2", VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLIGHT_RATE)),
        _ => ("special_air_s2_end", 1.0)
    };
    let correct = match (phase, ground) {
        (_, false) => *GROUND_CORRECT_KIND_AIR,
        (PHASE_START, true) => *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK,
        _ => *GROUND_CORRECT_KIND_GROUND
    };
    GroundModule::correct(boma, GroundCorrectKind(correct));
    play_motion(boma, motion, rate, inherit);
    match phase {
        PHASE_START => {
            KineticModule::change_kinetic(boma, if ground {*FIGHTER_KINETIC_TYPE_MOTION} else {*FIGHTER_KINETIC_TYPE_MOTION_AIR});
        }
        PHASE_FLIGHT => stop_energy(fighter, vx, vy, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLIGHT_BRAKE), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLIGHT_GRAVITY), VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLIGHT_FALL)),
        _ => {
            let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
            stop_energy(fighter, vx, vy, if ground {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::END_GROUND_BRAKE)} else {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::END_AIR_BRAKE)}, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::END_GRAVITY), fall);
        }
    }
}

// status main: first phase, then the loop
unsafe extern "C" fn missile_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    set_phase(fighter, PHASE_START);
    set_motion(fighter, false, 0.0, 0.0);
    fighter.sub_shift_status_main(L2CValue::Ptr(missile_main_loop as *const () as _))
}

// status main loop: startup, flight and the landing or fall after it
unsafe extern "C" fn missile_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    if phase(fighter) == PHASE_END && MotionModule::is_end(boma) {
        wait_or_fall(fighter);
        return 0.into();
    }
    if is_situation_changed(boma) {
        let (vx, vy) = speed(fighter);
        set_motion(fighter, true, vx, if ground {0.0} else {vy});
    }
    let t = count_frame(fighter);
    let lr = PostureModule::lr(boma);
    match phase(fighter) {
        PHASE_START => {
            if t == 3 {
                macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 6, 12, -3, 0, -80, 0, 1, true, 0.7);
                macros::LAST_EFFECT_SET_RATE(fighter, 1.5);
            }
            if t == 4 {
                macros::PLAY_SE(fighter, Hash40::new("se_palutena_appeal_l01"));
                super::super::sm4sh_voice(fighter, super::super::VOICE_S2);
            }
            if t == 17 && ground {
                macros::FOOT_EFFECT(fighter, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 10, 0, 0, 0, 0, 0, false);
            }
            if t == 20 {
                macros::EFFECT(fighter, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
            }
            if t == 24 {
                macros::PLAY_SE(fighter, Hash40::new("se_palutena_special_s2_01"));
            }
            if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::ANGELIC_MISSILE_START) {
                set_phase(fighter, PHASE_FLIGHT);
                set_motion(fighter, false, VarModule::get_float(fighter.battle_object, vars::palutena::tuning::SPEED_X) * lr, if ground {0.0} else {VarModule::get_float(fighter.battle_object, vars::palutena::tuning::SPEED_Y)});
                macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_gliderjump_red"), Hash40::new("hip"), 0, 0, 0, 0, 90, 0, 1.3, true);
                macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 6, -5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_damage_fire_fly"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, true);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_flyroll_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1.3, true);
                if ground {
                    macros::FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
                }
            }
        }
        PHASE_FLIGHT => {
            // claude code: red-orange streaks behind her (Sm4sh Missile e3-e5 flame lines, portrait Side2);
            // sys_attack_speedline lives 4 frames, so respawned every 4
            if t % 4 == 1 {
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7.5, -5, 0, 180, 0, 1, true);
                macros::LAST_EFFECT_SET_COLOR(fighter, 1.0, 0.35, 0.15);
            }
            if t == 2 {
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 13.0, 34, 82, 0, 55, 5.2, 0.0, 7.5, 2.5, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
            }
            let wall = GroundModule::is_touch(boma, (if lr > 0.0 {*GROUND_TOUCH_FLAG_RIGHT} else {*GROUND_TOUCH_FLAG_LEFT}) as u32);
            if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::FLIGHT) || wall {
                // flight over: hitboxes and flight effects off
                AttackModule::clear_all(fighter.module_accessor);
                for effect in ["palutena_gliderjump_red", "sys_damage_fire_fly", "sys_flyroll_smoke", "sys_attack_speedline"] {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
                }
                macros::EFFECT(fighter, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
                let (vx, vy) = speed(fighter);
                set_phase(fighter, PHASE_END);
                set_motion(fighter, false, if wall {0.0} else {vx * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ANGELIC_MISSILE_END_MUL_X)}, if ground {0.0} else {vy * VarModule::get_float(fighter.battle_object, vars::palutena::tuning::ANGELIC_MISSILE_END_MUL_Y)});
            }
        }
        _ => {
            if ground && t == 30 {
                macros::PLAY_STEP(fighter, Hash40::new("se_palutena_step_right_m"));
            }
            if ground && t == 37 {
                macros::PLAY_STEP(fighter, Hash40::new("se_palutena_step_left_m"));
            }
        }
    }
    0.into()
}

// status end: flight effects and hitboxes off
unsafe extern "C" fn missile_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    // flight over: hitboxes and flight effects off
    AttackModule::clear_all(fighter.module_accessor);
    for effect in ["palutena_gliderjump_red", "sys_damage_fire_fly", "sys_flyroll_smoke", "sys_attack_speedline"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_backlight"), false, false);
    0.into()
}
