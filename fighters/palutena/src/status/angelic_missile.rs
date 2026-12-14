use super::*;
use globals::*;
use config::Special;

// claude code: Angelic Missile (Sm4sh side custom 2). Ultimate has no such move, so side special is a status of
// its own (status/mod.rs own_status) playing Sm4sh's motions, ported into romfs: special_s2_start (27 frames,
// its Trans carries her 11.5 forward), the special_s2 spin (26 frames, looped at Sm4sh's rate 0.7) for the
// 26-frame flight, then special_s2_end (50 frames). Speeds are Sm4sh's (sheet group 14, Custom1 column, rows 5-16)
pub unsafe fn angelic_missile(fighter: &mut L2CFighterCommon) {
    own_status(fighter, Special::Side, *FIGHTER_STATUS_KIND_SPECIAL_S, side_special_pre as *const (), missile_main as *const (), missile_end as *const ());
}

const START: i32 = 27;
const FLIGHT: i32 = 26;
const FLIGHT_RATE: f32 = 1.0 / 0.7;
const SPEED_X: f32 = 2.6;
const SPEED_Y: f32 = 0.6;
const FLIGHT_BRAKE: f32 = 0.02;
const FLIGHT_GRAVITY: f32 = 0.024;
const FLIGHT_FALL: f32 = 1.1;
const END_MUL_X: f32 = 0.7;
const END_MUL_Y: f32 = 0.8;
const END_AIR_BRAKE: f32 = 0.02;
const END_GROUND_BRAKE: f32 = 0.09;
const END_GRAVITY: f32 = 0.04;

#[derive(Clone, Copy, PartialEq)]
enum Phase { Start, Flight, End }

#[derive(Clone, Copy)]
struct Missile { phase: Phase, timer: i32 }

static mut MISSILES: [Missile; 8] = [Missile { phase: Phase::Start, timer: 0 }; 8];

// this fighter's missile state
unsafe fn missile(boma: *mut BattleObjectModuleAccessor) -> &'static mut Missile {
    &mut MISSILES[entry(boma)]
}

// the phase's motion, ground handling and speeds for the situation. inherit: keep the frame and the speed
// (landing or walking off mid-move); otherwise the phase starts with (vx, vy)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool, vx: f32, vy: f32) {
    let boma = fighter.module_accessor;
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    let phase = missile(boma).phase;
    let (motion, rate) = match (phase, ground) {
        (Phase::Start, true) => ("special_s2_start", 1.0),
        (Phase::Flight, true) => ("special_s2", FLIGHT_RATE),
        (Phase::End, true) => ("special_s2_end", 1.0),
        (Phase::Start, false) => ("special_air_s2_start", 1.0),
        (Phase::Flight, false) => ("special_air_s2", FLIGHT_RATE),
        (Phase::End, false) => ("special_air_s2_end", 1.0)
    };
    let correct = match (phase, ground) {
        (_, false) => *GROUND_CORRECT_KIND_AIR,
        (Phase::Start, true) => *GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK,
        _ => *GROUND_CORRECT_KIND_GROUND
    };
    GroundModule::correct(boma, GroundCorrectKind(correct));
    if inherit {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, rate, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, rate, false, 0.0, false, false);
    }
    match phase {
        Phase::Start => {
            KineticModule::change_kinetic(boma, if ground {*FIGHTER_KINETIC_TYPE_MOTION} else {*FIGHTER_KINETIC_TYPE_MOTION_AIR});
        }
        Phase::Flight => stop_energy(fighter, vx, vy, FLIGHT_BRAKE, FLIGHT_GRAVITY, FLIGHT_FALL),
        Phase::End => {
            let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
            stop_energy(fighter, vx, vy, if ground {END_GROUND_BRAKE} else {END_AIR_BRAKE}, END_GRAVITY, fall);
        }
    }
}

// flight over: hitboxes and flight effects off
unsafe fn flight_off(fighter: &mut L2CFighterCommon) {
    AttackModule::clear_all(fighter.module_accessor);
    for effect in ["palutena_gliderjump_red", "sys_damage_fire_fly", "sys_flyroll_smoke", "sys_attack_speedline"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
}

// status main: first phase, then the loop
unsafe extern "C" fn missile_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    *missile(boma) = Missile { phase: Phase::Start, timer: 0 };
    set_motion(fighter, false, 0.0, 0.0);
    fighter.sub_shift_status_main(L2CValue::Ptr(missile_main_loop as *const () as _))
}

// status main loop: startup, flight and the landing or fall after it
unsafe extern "C" fn missile_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let state = missile(boma);
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    if state.phase == Phase::End && MotionModule::is_end(boma) {
        fighter.change_status((if ground {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL}).into(), false.into());
        return 0.into();
    }
    if !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma) {
        let (vx, vy) = speed(fighter);
        set_motion(fighter, true, vx, if ground {0.0} else {vy});
    }
    state.timer += 1;
    let t = state.timer;
    let lr = PostureModule::lr(boma);
    match state.phase {
        Phase::Start => {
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
                *state = Missile { phase: Phase::Flight, timer: 0 };
                set_motion(fighter, false, SPEED_X * lr, if ground {0.0} else {SPEED_Y});
                macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_gliderjump_red"), Hash40::new("hip"), 0, 0, 0, 0, 90, 0, 1.3, true);
                macros::EFFECT(fighter, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 6, -5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_damage_fire_fly"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, true);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_flyroll_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 1.3, true);
                if ground {
                    macros::FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
                }
            }
        }
        Phase::Flight => {
            // claude code: red-orange streaks behind her (Sm4sh Missile e3-e5 flame lines, portrait Side2);
            // sys_attack_speedline lives 4 frames, so respawned every 4
            if t % 4 == 1 {
                macros::EFFECT_FOLLOW(fighter, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 7.5, -5, 0, 0, 0, 1, true);
                macros::LAST_EFFECT_SET_COLOR(fighter, 1.0, 0.35, 0.15);
            }
            if t == 2 {
                macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 13.0, 34, 82, 0, 55, 5.2, 0.0, 7.5, 2.5, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
            }
            let wall = GroundModule::is_touch(boma, (if lr > 0.0 {*GROUND_TOUCH_FLAG_RIGHT} else {*GROUND_TOUCH_FLAG_LEFT}) as u32);
            if t >= FLIGHT || wall {
                flight_off(fighter);
                macros::EFFECT(fighter, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
                let (vx, vy) = speed(fighter);
                *state = Missile { phase: Phase::End, timer: 0 };
                set_motion(fighter, false, if wall {0.0} else {vx * END_MUL_X}, if ground {0.0} else {vy * END_MUL_Y});
            }
        }
        Phase::End => {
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
    flight_off(fighter);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_backlight"), false, false);
    0.into()
}
