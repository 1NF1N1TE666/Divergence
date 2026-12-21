use super::*;
use globals::*;
use config::Special;

// claude code: Jump Glide (Sm4sh up custom 2). A launch and a slow fall in a status of its own, no real glide status
// (1NF1N1TE). Sm4sh's motions, ported into romfs: special_hi2_start (16 frames, crouch), special_hi2 (41 frames, the
// glide pose, held on its last frame), special_hi2_end (43 frames, back to a fall pose), then helpless fall.
// Speeds are Sm4sh's (sheet group 15, Custom1 column, rows 15-29)
pub unsafe fn jump_glide(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Up, *FIGHTER_STATUS_KIND_SPECIAL_HI, up_special_pre as *const (), glide_main as *const (), glide_end as *const ());
}

const START: i32 = 16;
// Sm4sh startup: speed x0.6 / y0.7, then Warp's startup gravity 0.03 to 0.75 (rows 1-3, same in Ultimate)
const START_MUL_X: f32 = 0.6;
const START_MUL_Y: f32 = 0.7;
const START_GRAVITY: f32 = 0.03;
const START_FALL: f32 = 0.75;
const LAUNCH_X: f32 = 0.8;
const LAUNCH_Y_GROUND: f32 = 1.8;
const LAUNCH_Y_AIR: f32 = 3.5;
// from the launch: 150 frames, forward speed steered 0.35 to 2.5 by 0.08 a frame past stick 0.3;
// once she stops rising, gravity 0.01 to a 0.5 fall
const GLIDE: i32 = 150;
const STICK: f32 = 0.3;
const ACCEL: f32 = 0.08;
const MIN_X: f32 = 0.35;
const MAX_X: f32 = 2.5;
const GLIDE_GRAVITY: f32 = 0.01;
const GLIDE_FALL: f32 = 0.5;
// Sm4sh row 27 (18 frames): read as the first launch frame an aerial may cancel into
const AERIAL: i32 = 18;
const LANDING: f32 = 30.0;
// Sm4sh helpless air speed x0.8, Ultimate raised Warp's to x1.0: same ratio here
const FALL_X_MUL: f32 = 1.0;

// the move's phases
const PHASE_START: i32 = 0;
const PHASE_GLIDE: i32 = 1;
const PHASE_END: i32 = 2;

// startup motion and speeds for the situation. inherit: keep the frame (walked off or landed mid-startup)
unsafe fn start_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    start_pose(fighter, "special_hi2_start", "special_air_hi2_start", inherit);
    let (vx, vy) = speed(fighter);
    if ground {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, if inherit {vx} else {vx * START_MUL_X}, 0.0, brake, 0.0, 0.0);
    } else {
        stop_energy(fighter, if inherit {vx} else {vx * START_MUL_X}, if inherit {vy} else {vy * START_MUL_Y}, 0.0, START_GRAVITY, START_FALL);
    }
}

// status main: startup for the situation, then the loop
unsafe extern "C" fn glide_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    set_phase(fighter, PHASE_START);
    VarModule::off_flag(fighter.battle_object, vars::palutena::instance::JUMP_GLIDE_HELPLESS);
    start_motion(fighter, false);
    macros::EFFECT(fighter, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light_trace"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    EffectModule::enable_sync_init_pos_last(boma);
    fighter.sub_shift_status_main(L2CValue::Ptr(glide_main_loop as *const () as _))
}

// status main loop: startup, launch, glide and the cancels out of it
unsafe extern "C" fn glide_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let lr = PostureModule::lr(boma);
    if phase(fighter) == PHASE_START {
        if is_situation_changed(boma) {
            start_motion(fighter, true);
        }
        if count_frame(fighter) >= START {
            set_phase(fighter, PHASE_GLIDE);
            VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, LAUNCH_X);
            MotionModule::change_motion(boma, Hash40::new(if ground {"special_hi2"} else {"special_air_hi2"}), 0.0, 1.0, false, 0.0, false, false);
            launch(fighter, LAUNCH_X * lr, if ground {LAUNCH_Y_GROUND} else {LAUNCH_Y_AIR});
            macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
            macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light_trace"), Hash40::new("footr"), 0, 0, 0, 0, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
            macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light_trace"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 1.3, true);
            EffectModule::enable_sync_init_pos_last(boma);
        }
        return 0.into();
    }
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 0.into();
    }
    let t = count_frame(fighter);
    if ground && t > 2 {
        landing_special(fighter, LANDING);
        return 0.into();
    }
    match phase(fighter) {
        PHASE_GLIDE => {
            if t >= AERIAL && attack_pressed(fighter) {
                VarModule::on_flag(fighter.battle_object, vars::palutena::instance::JUMP_GLIDE_HELPLESS);
                fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_AIR.into(), true.into());
                return 0.into();
            }
            let stick = ControlModule::get_stick_x(boma) * lr;
            let mut speed_x = VarModule::get_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED);
            if stick > STICK {
                speed_x += ACCEL;
            } else if stick < -STICK {
                speed_x -= ACCEL;
            }
            speed_x = speed_x.clamp(MIN_X, MAX_X);
            VarModule::set_float(fighter.battle_object, vars::palutena::status::SPECIAL_SPEED, speed_x);
            // claude code: feathers shed from her wings behind her while gliding (her smashes' palutena_feather, 0.6)
            if t % 12 == 1 {
                macros::EFFECT(fighter, Hash40::new("palutena_feather"), Hash40::new("top"), 0, 14, -5, 0, 0, 0, 0.6, 0, 2, 2, 0, 0, 0, true);
            }
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, speed_x * lr, 0.0);
            if !VarModule::is_flag(fighter.battle_object, vars::palutena::status::JUMP_GLIDE_FALLING) && speed(fighter).1 <= 0.0 {
                VarModule::on_flag(fighter.battle_object, vars::palutena::status::JUMP_GLIDE_FALLING);
                set_gravity(fighter, GLIDE_GRAVITY, GLIDE_FALL);
            }
            if t >= GLIDE {
                set_phase(fighter, PHASE_END);
                MotionModule::change_motion(boma, Hash40::new("special_hi2_end"), 0.0, 1.0, false, 0.0, false, false);
                macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
                macros::EFFECT(fighter, Hash40::new("sys_bound_smoke"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
                let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
                let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
                set_gravity(fighter, gravity, fall);
                let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
                sv_kinetic_energy!(set_brake, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, brake, 0.0);
            }
        }
        _ => {
            if MotionModule::is_end(boma) {
                fall_special(fighter, LANDING, FALL_X_MUL);
            }
        }
    }
    0.into()
}

// status end: glide effects off
unsafe extern "C" fn glide_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_final_gliderjump"), false, false);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light_trace"), false, false);
    0.into()
}

// an aerial out of the glide stays helpless: at its end (or its first cancel frame) helpless fall instead of acting
pub unsafe extern "C" fn helpless_aerial(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if !VarModule::is_flag(fighter.battle_object, vars::palutena::instance::JUMP_GLIDE_HELPLESS) {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        return;
    }
    if status != *FIGHTER_STATUS_KIND_ATTACK_AIR || fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND {
        VarModule::off_flag(fighter.battle_object, vars::palutena::instance::JUMP_GLIDE_HELPLESS);
        return;
    }
    if MotionModule::is_end(boma) || CancelModule::is_enable_cancel(boma) {
        VarModule::off_flag(fighter.battle_object, vars::palutena::instance::JUMP_GLIDE_HELPLESS);
        fall_special(fighter, LANDING, FALL_X_MUL);
    }
}
