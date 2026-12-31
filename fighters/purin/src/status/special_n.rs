// Relentless and Raging Rollout (neutral special customs): status changes on top of Rollout.

use super::*;
use globals::*;

// claude code: Relentless Rollout (Sm4sh custom N2) passes through what it hits. Ultimate's Rollout has no
// hit check in its lua status scripts: the game itself sends a rolling Jigglypuff that lands a hit to
// SPECIAL_N_HIT_END, the bounce. For this custom HIT_END's pre sends it straight back into the roll it
// came from (set_status_kind_interrupt, nothing of HIT_END runs). The roll's statuses keep all their work
// values between statuses, but its init and main start the roll over (speed from the launch speed, facing
// from the start, motion at frame 0), so the roll as it was a frame earlier is saved first and put back
// once the roll's main has run (put_back).
//
// The hits: the roll's ACMD (acmd/specials.rs) puts out box 1, outside the box 0 that the game scales by
// speed, each frame at 1-2% by speed (damage). A new status starts a new hit list, so after a pass-through
// the box stays off for REHIT frames (box_off), the same gap as the box's own rehit rate.

pub const REHIT: i32 = 3;

#[derive(Clone, Copy)]
struct Roll {
    saved: bool,
    lr: f32,
    move_dir: f32,
    reserve_dir: f32,
    stop: (f32, f32),
    control: (f32, f32),
    gravity: f32,
    frame: f32
}

const EMPTY: Roll = Roll { saved: false, lr: 1.0, move_dir: 1.0, reserve_dir: 0.0, stop: (0.0, 0.0), control: (0.0, 0.0), gravity: 0.0, frame: 0.0 };

static mut ROLLS: [Roll; 8] = [EMPTY; 8];
static mut BOX_OFF: [i32; 8] = [0; 8];

// this fighter's entry slot, 0 to 7
unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize
}

// a kinetic energy's current speed
unsafe fn energy_speed(boma: *mut BattleObjectModuleAccessor, id: i32) -> (f32, f32) {
    let energy = KineticModule::get_energy(boma, id) as *mut smash::app::KineticEnergy;
    (lua_bind::KineticEnergy::get_speed_x(energy), lua_bind::KineticEnergy::get_speed_y(energy))
}

// saves the roll and sends the bounce straight back into it
unsafe extern "C" fn relentless_hit_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let prev = StatusModule::prev_status_kind(boma, 0);
    // true for the ground or air rolling status
    if !(prev == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL || prev == *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR) {
        return smashline::original_status(Pre, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HIT_END)(fighter);
    }
    ROLLS[entry(boma)] = Roll {
        saved: true,
        lr: PostureModule::lr(boma),
        move_dir: WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_MOVE_DIR),
        reserve_dir: WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_RESERVE_DIR),
        stop: energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP),
        control: energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL),
        gravity: energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY).1,
        frame: MotionModule::frame(boma)
    };
    BOX_OFF[entry(boma)] = REHIT;
    StatusModule::set_status_kind_interrupt(boma, prev);
    1.into()
}

// the roll as it was before the pass-through, over what the roll's init and main set
unsafe fn put_back(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let roll = ROLLS[entry(boma)];
    if !roll.saved {
        return;
    }
    ROLLS[entry(boma)].saved = false;
    PostureModule::set_lr(boma, roll.lr);
    PostureModule::update_rot_y_lr(boma);
    WorkModule::set_float(boma, roll.move_dir, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_MOVE_DIR);
    WorkModule::set_float(boma, roll.reserve_dir, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_RESERVE_DIR);
    if KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, roll.stop.0, roll.stop.1);
    }
    if KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_CONTROL) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, roll.control.0, roll.control.1);
    }
    if KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, roll.gravity);
    }
    MotionModule::set_frame(boma, roll.frame, false);
}

// ground roll: vanilla main, then the saved roll restored
unsafe extern "C" fn relentless_roll_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let main = smashline::original_status(Main, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL)(fighter);
    put_back(fighter);
    main
}

// air roll: vanilla main, then the saved roll restored
unsafe extern "C" fn relentless_roll_air_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let main = smashline::original_status(Main, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR)(fighter);
    put_back(fighter);
    main
}

// for the roll's ACMD, once a frame: true while the box stays off after a pass-through
pub unsafe fn box_off(boma: *mut BattleObjectModuleAccessor) -> bool {
    let left = &mut BOX_OFF[entry(boma)];
    if *left > 0 {
        *left -= 1;
        return true;
    }
    false
}

// 1% at the roll's slowest speed (x_spd_min) up to 2% at its fastest (x_spd_max), from this custom's row
pub unsafe fn damage(boma: *mut BattleObjectModuleAccessor) -> f32 {
    let min = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_min"));
    let max = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("x_spd_max"));
    let speed = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
    let ratio = if max > min { ((speed - min) / (max - min)).clamp(0.0, 1.0) } else { (speed / max).clamp(0.0, 1.0) };
    1.0 + ratio
}

// claude code: Raging Rollout (Sm4sh custom N3) can't turn around while rolling. The roll's exec turns
// Jigglypuff when |stick x| passes WORK_FLOAT_TURN_STICK against MOVE_DIR; a stick never passes 2.0.
unsafe extern "C" fn raging_roll_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::set_float(fighter.module_accessor, 2.0, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_TURN_STICK);
    smashline::original_status(Exec, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL)(fighter)
}

// the air version of raging_roll_exec
unsafe extern "C" fn raging_roll_air_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::set_float(fighter.module_accessor, 2.0, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_TURN_STICK);
    smashline::original_status(Exec, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR)(fighter)
}

// installs the Raging Rollout status changes (for Custom::statuses)
pub unsafe fn raging(fighter: &mut L2CFighterCommon) {
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, raging_roll_exec as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, raging_roll_air_exec as *const ());
}

// installs the Relentless Rollout status changes (for Custom::statuses)
pub unsafe fn relentless(fighter: &mut L2CFighterCommon) {
    ROLLS[entry(fighter.module_accessor)] = EMPTY;
    BOX_OFF[entry(fighter.module_accessor)] = 0;
    let (hit_end, roll, roll_air) = (*FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HIT_END, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR);
    config::custom_status(fighter, Special::Neutral, hit_end, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, relentless_hit_end_pre as *const ());
    config::custom_status(fighter, Special::Neutral, roll, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, relentless_roll_main as *const ());
    config::custom_status(fighter, Special::Neutral, roll_air, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, relentless_roll_air_main as *const ());
}

// claude code: Close Combat on Rollout passes through what it hits, but hits only once: Relentless
// Rollout's way back into the roll, with box 0 off for the rest of that rollout (the roll's ACMD leaves it
// out, and exec clears the one the game puts back with speed).
static mut SPENT: [bool; 8] = [false; 8];

// true once this rollout has landed its hit
pub unsafe fn spent(boma: *mut BattleObjectModuleAccessor) -> bool {
    SPENT[entry(boma)]
}

// a new rollout has its hit again
unsafe extern "C" fn close_combat_start_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    SPENT[entry(fighter.module_accessor)] = false;
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_N)(fighter)
}

// marks the hit as spent, then goes back into the roll
unsafe extern "C" fn close_combat_hit_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    SPENT[entry(fighter.module_accessor)] = true;
    relentless_hit_end_pre(fighter)
}

// ground roll: box 0 stays off once spent
unsafe extern "C" fn close_combat_roll_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let exec = smashline::original_status(Exec, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL)(fighter);
    if spent(fighter.module_accessor) {
        AttackModule::clear(fighter.module_accessor, 0, false);
    }
    exec
}

// the air version of close_combat_roll_exec
unsafe extern "C" fn close_combat_roll_air_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let exec = smashline::original_status(Exec, fighter, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR)(fighter);
    if spent(fighter.module_accessor) {
        AttackModule::clear(fighter.module_accessor, 0, false);
    }
    exec
}

// installs the Close Combat status changes (for Custom::statuses)
pub unsafe fn close_combat(fighter: &mut L2CFighterCommon) {
    ROLLS[entry(fighter.module_accessor)] = EMPTY;
    SPENT[entry(fighter.module_accessor)] = false;
    let (hit_end, roll, roll_air) = (*FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HIT_END, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR);
    config::custom_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_N, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, close_combat_start_main as *const ());
    config::custom_status(fighter, Special::Neutral, hit_end, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, close_combat_hit_end_pre as *const ());
    config::custom_status(fighter, Special::Neutral, roll, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, relentless_roll_main as *const ());
    config::custom_status(fighter, Special::Neutral, roll_air, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, relentless_roll_air_main as *const ());
    config::custom_status(fighter, Special::Neutral, roll, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, close_combat_roll_exec as *const ());
    config::custom_status(fighter, Special::Neutral, roll_air, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, close_combat_roll_air_exec as *const ());
}

// claude code: Flaming Straight Lunge on Rollout passes through what it hits (Relentless Rollout's way back
// into the roll, with the boxes off for 8 frames) and blasts at the end, by how far the roll was charged.
static mut CHARGE: [f32; 8] = [0.0; 8];

// this rollout's charge, 0 to 1
pub unsafe fn charge(boma: *mut BattleObjectModuleAccessor) -> &'static mut f32 {
    &mut CHARGE[entry(boma)]
}

// Relentless Rollout's pass-through with the longer gap between hits
unsafe extern "C" fn flaming_hit_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = relentless_hit_end_pre(fighter);
    BOX_OFF[entry(fighter.module_accessor)] = 8;
    ret
}

// installs the Flaming Straight Lunge status changes (for Custom::statuses)
pub unsafe fn flaming(fighter: &mut L2CFighterCommon) {
    relentless(fighter);
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HIT_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, flaming_hit_end_pre as *const ());
}

// claude code: Shocking Skull Bash on Rollout passes through what it hits (Relentless Rollout's way back into
// the roll): a dragging electric box, then one blast. Both are timed from the roll's start, and a pass-through
// restarts the roll's scripts, so the frame count and "the blast has hit" are kept here.
static mut SHOCK: [(i32, bool); 8] = [(0, false); 8];

// this rollout's frames so far, and whether its blast has hit
pub unsafe fn shock(boma: *mut BattleObjectModuleAccessor) -> &'static mut (i32, bool) {
    &mut SHOCK[entry(boma)]
}

// a new rollout counts from the start
unsafe extern "C" fn shocking_start_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let id = entry(fighter.module_accessor);
    SHOCK[id] = (0, false);
    BOX_OFF[id] = 0;
    CHARGE[id] = 0.0;
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_N)(fighter)
}

// a hit after the pull's frames was the blast
unsafe extern "C" fn shocking_hit_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let shock = shock(fighter.module_accessor);
    if shock.0 > 17 {
        shock.1 = true;
    }
    relentless_hit_end_pre(fighter)
}

// installs the Shocking Rollout status changes (for Custom::statuses)
pub unsafe fn shocking(fighter: &mut L2CFighterCommon) {
    relentless(fighter);
    config::custom_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_N, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, shocking_start_main as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_HIT_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, shocking_hit_end_pre as *const ());
}

// claude code: Shadow Strike on Rollout. The roll holds still for 8 frames, then crosses unseen and intangible
// (attack_speed keeps its box off); the end script strikes where it arrives. The roll's script is stopped on
// its first frame, so the windup, the vanishing and the departure are counted here.
static mut SHADOW: [i32; 8] = [0; 8];
static mut STRIKE: [(f32, bool); 8] = [(0.0, false); 8];

// this rollout's charge (0 to 1) and whether the stick was held back at launch
pub unsafe fn strike(boma: *mut BattleObjectModuleAccessor) -> (f32, bool) {
    STRIKE[entry(boma)]
}

// a new rollout counts from the start
unsafe extern "C" fn shadow_start_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    SHADOW[entry(fighter.module_accessor)] = 0;
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_N)(fighter)
}

// ground and air roll: windup, then unseen travel at the launch speed
unsafe extern "C" fn shadow_roll_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    // a stick never passes 2.0, so no turning
    WorkModule::set_float(boma, 2.0, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_TURN_STICK);
    let exec = smashline::original_status(Exec, fighter, StatusModule::status_kind(boma))(fighter);
    let id = entry(boma);
    SHADOW[id] += 1;
    let frame = SHADOW[id];
    let speed = WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs();
    let air = StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR;
    match frame {
        1 => {
            let back = ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5;
            STRIKE[id] = (((speed - 1.63) / 1.47).clamp(0.0, 1.0), back);
            FLASH(fighter, 1.0, 1.0, 1.0, 0.588);
            EFFECT(fighter, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
            if !air {
                FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
            }
        }
        3 | 6 => {
            COL_NORMAL(fighter);
        }
        4 => {
            FLASH(fighter, 1.0, 1.0, 0.0, 0.392);
        }
        5 => {
            PLAY_SE(fighter, Hash40::new("se_purin_special_n02"));
        }
        _ => {}
    }
    let (x, y) = if frame <= 8 {
        (0.0, if air { 1.8 - 0.2 * (frame - 1) as f32 } else { 0.0 })
    } else {
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
        (speed * WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_MOVE_DIR), 0.0)
    };
    if KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, x, y);
    }
    if air && KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
    }
    exec
}

// installs the Shadow Strike status changes (for Custom::statuses)
pub unsafe fn shadow(fighter: &mut L2CFighterCommon) {
    SHADOW[entry(fighter.module_accessor)] = 0;
    config::custom_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_N, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, shadow_start_main as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, shadow_roll_exec as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, shadow_roll_exec as *const ());
}

// ground and air roll of Shadow Dash: windup, then unseen travel at a fixed speed
unsafe extern "C" fn shadow_dash_roll_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    // a stick never passes 2.0, so no turning
    WorkModule::set_float(boma, 2.0, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_TURN_STICK);
    let exec = smashline::original_status(Exec, fighter, StatusModule::status_kind(boma))(fighter);
    let id = entry(boma);
    SHADOW[id] += 1;
    let frame = SHADOW[id];
    let air = StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR;
    match frame {
        1 => {
            STRIKE[id] = (0.0, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
        }
        3 => {
            FLASH(fighter, 1.0, 1.0, 1.0, 0.1);
        }
        4 => {
            EFFECT(fighter, Hash40::new("sys_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, false);
            if !air {
                FOOT_EFFECT(fighter, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, false);
            }
        }
        5 => {
            FLASH_FRM(fighter, 10, 1.0, 1.0, 1.0, 0.7);
            PLAY_SE(fighter, Hash40::new("se_purin_special_n02"));
        }
        12 => {
            COL_NORMAL(fighter);
        }
        _ => {}
    }
    let (x, y) = if frame <= 8 {
        (0.0, if air { 0.857 - 0.05 * (frame - 1) as f32 } else { 0.0 })
    } else {
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
        let speed = WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_SPEED).abs();
        (speed * WorkModule::get_float(boma, *FIGHTER_PURIN_STATUS_SPECIAL_N_WORK_FLOAT_MOVE_DIR), 0.0)
    };
    if KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, x, y);
    }
    if air && KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
    }
    exec
}

// installs the Shadow Dash status changes (for Custom::statuses)
pub unsafe fn shadow_dash(fighter: &mut L2CFighterCommon) {
    SHADOW[entry(fighter.module_accessor)] = 0;
    config::custom_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_N, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, shadow_start_main as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, shadow_dash_roll_exec as *const ());
    config::custom_status(fighter, Special::Neutral, *FIGHTER_PURIN_STATUS_KIND_SPECIAL_N_ROLL_AIR, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, shadow_dash_roll_exec as *const ());
}
