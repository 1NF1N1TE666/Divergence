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

const START: i32 = 27;
const FLIGHT: i32 = 26;
const FLIGHT_RATE: f32 = 1.0 / 0.7;
const FLIGHT_BRAKE: f32 = 0.02;

// what differs between Angelic, Floating and Quick Missile
struct Missile {
    speed_x: f32,
    speed_y: f32,
    gravity: f32,
    fall: f32,
    damage: f32,
    angle: u64,
    hitlag: f32,
    end_lag_ground: f32,
    end_lag_air: f32,
    end_ground_brake: f32,
    end_air_brake: f32,
    end_air_carry: f32,
    end_gravity: f32
}

const ANGELIC: Missile = Missile { speed_x: 2.6, speed_y: 0.6, gravity: 0.024, fall: 1.1, damage: 13.0, angle: 34, hitlag: 1.3, end_lag_ground: 1.0, end_lag_air: 1.0, end_ground_brake: 0.09, end_air_brake: 0.02, end_air_carry: 0.7, end_gravity: 0.04 };
const FLOATING: Missile = Missile { speed_x: 2.23, speed_y: 0.0, gravity: 0.0, fall: 0.0, damage: 8.7, angle: 30, hitlag: 1.3, end_lag_ground: 1.0, end_lag_air: 1.0, end_ground_brake: 0.09, end_air_brake: 0.02, end_air_carry: 0.7, end_gravity: 0.04 };
const QUICK: Missile = Missile { speed_x: 3.9, speed_y: 0.3, gravity: 0.014, fall: 0.41, damage: 10.8, angle: 34, hitlag: 0.43, end_lag_ground: 1.65, end_lag_air: 1.35, end_ground_brake: 0.054, end_air_brake: 0.05, end_air_carry: 1.0, end_gravity: 0.06 };

const END_MUL_X: f32 = 0.7;
const END_MUL_Y: f32 = 0.8;

// the move's phases
const PHASE_START: i32 = 0;
const PHASE_FLIGHT: i32 = 1;
const PHASE_END: i32 = 2;

// the missile this slot's side special is
unsafe fn missile(boma: *mut BattleObjectModuleAccessor) -> &'static Missile {
    match config::custom_number(boma, Special::Side) {
        3 => &FLOATING,
        5 => &QUICK,
        _ => &ANGELIC
    }
}

// the phase's motion, ground handling and speeds for the situation. inherit: keep the frame and the speed
// (landing or walking off mid-move); otherwise the phase starts with (vx, vy)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let phase = phase(fighter);
    let values = missile(boma);
    let (motion, rate) = match (phase, ground) {
        (PHASE_START, true) => ("special_s2_start", 1.0),
        (PHASE_FLIGHT, true) => ("special_s2", FLIGHT_RATE),
        (PHASE_END, true) => ("special_s2_end", 1.0 / values.end_lag_ground),
        (PHASE_START, false) => ("special_air_s2_start", 1.0),
        (PHASE_FLIGHT, false) => ("special_air_s2", FLIGHT_RATE),
        _ => ("special_air_s2_end", 1.0 / values.end_lag_air)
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
        PHASE_FLIGHT => stop_energy(fighter, vx, vy, FLIGHT_BRAKE, values.gravity, values.fall),
        _ => {
            let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
            stop_energy(fighter, vx, vy, if ground {values.end_ground_brake} else {values.end_air_brake}, values.end_gravity, fall);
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
    let values = missile(boma);
    let number = config::custom_number(boma, Special::Side);
    match phase(fighter) {
        PHASE_START => {
            // claude code: Floating and Quick Missile charge as Luigi's Green Missile does now: a copy of his hold
            // effect (gold and slow, or red and fast) with dust at her feet
            if number != 2 {
                if t == 1 {
                    let hold = if number == 3 {"palutena_missile_hold_gold"} else {"palutena_missile_hold_red"};
                    macros::EFFECT_FOLLOW_NO_STOP(fighter, Hash40::new(hold), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1, true);
                    if number == 5 {
                        macros::LAST_EFFECT_SET_COLOR(fighter, if ground {1.0} else {1.098}, 0.471, 0.471);
                    }
                    macros::LAST_EFFECT_SET_RATE(fighter, if number == 3 {0.8} else {1.5});
                }
                if ground && (t - 1) % (if number == 3 {15} else {10}) == 0 {
                    macros::FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 10, 0, 4, 0, 0, 0, false);
                }
            }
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
            if t >= START {
                for effect in ["palutena_missile_hold_gold", "palutena_missile_hold_red"] {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
                }
                set_phase(fighter, PHASE_FLIGHT);
                set_motion(fighter, false, values.speed_x * lr, if ground {0.0} else {values.speed_y});
                // claude code: all three fly on her own glide trail, red on Angelic and Quick, plain on Floating;
                // embers on Angelic only, smoke bigger on Floating and smaller on Quick
                let trail = if number == 3 {"palutena_final_gliderjump"} else {"palutena_gliderjump_red"};
                macros::EFFECT_FOLLOW_NO_STOP(fighter, Hash40::new(trail), Hash40::new("hip"), 0, 0, 0, 0, 90, 0, 1.3, true);
                if number == 2 {
                    macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_damage_fire_fly"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, true);
                }
                macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 6, -5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
                let puffs = match number { 3 => 1.8, 5 => 1.0, _ => 1.3 };
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_flyroll_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, puffs, true);
                if ground && number == 2 {
                    macros::FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
                }
            }
        }
        PHASE_FLIGHT => {
            // claude code: streaks behind her, red-orange on Angelic, Luigi's own on Quick Missile, none on Floating;
            // sys_attack_speedline lives 4 frames, so respawned
            if number == 2 && t % 4 == 1 {
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7.5, -5, 0, 180, 0, 1, true);
                macros::LAST_EFFECT_SET_COLOR(fighter, 1.0, 0.35, 0.15);
            }
            if number == 5 && t % 3 == 1 {
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7.5, -5, 0, 180, 0, 1.2, true);
                macros::LAST_EFFECT_SET_ALPHA(fighter, 0.8);
            }
            if number != 2 && t == 3 && ground {
                macros::LANDING_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
            }
            // claude code: a string of smoke puffs behind her, big on Floating, small and close on Quick
            if number == 3 && t % 6 == 1 {
                macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 7.5, -6, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
            }
            if number == 5 && t % 4 == 1 {
                macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 6, -5, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
            }
            if t == 2 {
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), values.damage, values.angle, 82, 0, 55, 5.2, 0.0, 7.5, 2.5, None, None, None, values.hitlag, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
            }
            let wall = GroundModule::is_touch(boma, (if lr > 0.0 {*GROUND_TOUCH_FLAG_RIGHT} else {*GROUND_TOUCH_FLAG_LEFT}) as u32);
            if t >= FLIGHT || wall {
                // flight over: hitboxes and flight effects off; Floating and Quick keep their trail 3 more frames
                AttackModule::clear_all(fighter.module_accessor);
                for effect in ["sys_damage_fire_fly", "sys_flyroll_smoke", "sys_attack_speedline"] {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
                }
                if number == 2 {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_gliderjump_red"), false, false);
                }
                macros::EFFECT(fighter, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
                let (vx, vy) = speed(fighter);
                set_phase(fighter, PHASE_END);
                set_motion(fighter, false, if wall {0.0} else {vx * if ground {END_MUL_X} else {values.end_air_carry}}, if ground {0.0} else {vy * END_MUL_Y});
            }
        }
        _ => {
            if number != 2 && t == 3 {
                for effect in ["palutena_gliderjump_red", "palutena_final_gliderjump"] {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
                }
            }
            if ground && t == (30.0 * values.end_lag_ground) as i32 {
                macros::PLAY_STEP(fighter, Hash40::new("se_palutena_step_right_m"));
            }
            if ground && t == (37.0 * values.end_lag_ground) as i32 {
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
    for effect in ["palutena_gliderjump_red", "palutena_final_gliderjump", "sys_damage_fire_fly", "sys_flyroll_smoke", "sys_attack_speedline", "palutena_missile_hold_gold", "palutena_missile_hold_red"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_backlight"), false, false);
    0.into()
}
