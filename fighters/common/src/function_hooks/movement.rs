#![allow(improper_ctypes_definitions)]
// movement: kinetic energies, jumps, ground collision and ECB
use super::*;
use std::mem::transmute;
use smash_rs::cpp::simd::{Vector2, Vector3, Vector4};

// energy hooks: Divergence's own motion energy update replaces the game's, and friction grows with speed above the max

// hdr: based on HDR's motion energy rewrite (fighters/common/src/function_hooks/energy/motion.rs and
// energy/mod.rs): the energy layouts, the game functions below and motion_update's flow. condensed here
#[derive(Copy, Clone)]
#[repr(C)]
struct PaddedVec2 { x: f32, y: f32, padding: u64 }

impl PaddedVec2 {
    // a 2D vector padded to the game's 16-byte layout
    fn new(x: f32, y: f32) -> Self { Self { x, y, padding: 0 } }
}

#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
enum ResetType {
    GroundTransLoop = 0x0, GroundTransLoopGekikara, GroundTrans, GroundTransIgnoreNorm,
    AirTrans, AirTransAngle, AirTransY, AirTransAngleSuperJumpPunch, AirTrans2nd,
    CliffTransIntp, CliffTrans, CliffTransGround, LadderMove, LadderTrans,
}

#[repr(C)]
struct MotionEnergy {
    _vtable: u64,
    _x8: u64,
    speed: PaddedVec2,
    _rot_speed: PaddedVec2,
    _enable: bool,
    _unk: [u8; 0xF],
    accel: PaddedVec2,
    speed_max: PaddedVec2,
    speed_brake: PaddedVec2,
    speed_limit: PaddedVec2,
    _x80: u8,
    _consider_ground_friction: bool,
    active_flag: bool,
    _x83: u8,
    reset_type: ResetType,
    lr: f32,
    angle: f32,
    angle_whole: f32,
    angle_intp_end: f32,
    angle_intp_frames_remaining: i32,
    speed_mul: f32,
    prev_speed: PaddedVec2,
    speed_mul_2nd: PaddedVec2,
    update_flag: bool,
}

// game function: the vanilla motion energy update
#[skyline::from_offset(0x47bf90)]
extern "C" fn process_energy(energy: &mut MotionEnergy, boma: &mut BattleObjectModuleAccessor);

// game function: tilts a speed along the ground's slope
#[skyline::from_offset(0x47b4f0)]
extern "C" fn adjust_speed_for_ground_normal(speed: Vector2, boma: &mut BattleObjectModuleAccessor) -> Vector2;

// game function: keeps a moving fighter from walking off a ledge
#[skyline::from_offset(0x6941e0)]
extern "C" fn handle_cliff(boma: &mut BattleObjectModuleAccessor, vec: &Vector4f) -> Vector4;

impl MotionEnergy {
    // sets accel, max speed and speed on a motion energy and runs the game's update on it
    unsafe fn set_and_process(&mut self, accel: PaddedVec2, speed_max: PaddedVec2, speed: PaddedVec2, boma: &mut BattleObjectModuleAccessor) {
        self.accel = accel;
        self.speed_max = speed_max;
        process_energy(self, boma);
        self.active_flag = true;
        self.prev_speed = speed;
    }
}

// motion energy update: moves the fighter by the animation's translation on ground and
// in the air, following ground slopes and ledges
#[skyline::hook(offset = 0x6d5cb0)]
unsafe fn motion_update(energy: &mut MotionEnergy, boma: &mut BattleObjectModuleAccessor) {
    use ResetType::*;
    let reset_type = energy.reset_type;
    // claude code: a ground motion playing off the ground keeps its up and down movement. vanilla zeroes it (speed_limit y = 0)
    // and GroundTrans turns the whole movement into forward speed when there is no floor to follow
    let is_ground_type = matches!(reset_type, GroundTransLoop | GroundTransLoopGekikara | GroundTrans | GroundTransIgnoreNorm);
    let is_ground = is_ground_type && GroundModule::get_correct(boma) != *GROUND_CORRECT_KIND_AIR;
    let is_2nd = reset_type == AirTrans2nd;
    let zero = PaddedVec2::new(0.0, 0.0);
    let mm = *(boma as *const BattleObjectModuleAccessor as *const u64).add(0x88 / 8);
    let vt = *(mm as *const *const u64);

    energy.active_flag = true;
    let is_updating_energy: extern "C" fn(u64) -> bool = transmute(*vt.add(if is_2nd { 0x1f0 / 8 } else { 0x1e8 / 8 }));
    if !is_updating_energy(mm) {
        if reset_type == LadderMove {
            energy.set_and_process(PaddedVec2::new(-energy.speed.x, -energy.speed.y), zero, zero, boma);
            return;
        }
        let backup_brake = energy.speed_brake;
        if is_ground {
            energy.speed_limit = PaddedVec2::new(boma.get_param_float("common", "ground_speed_limit"), 0.0);
        }
        energy.set_and_process(zero, zero, zero, boma);
        energy.speed_brake = backup_brake;
        return;
    }

    // claude code: a held jab 1 restarts the jab over and over, and each restart would carry the last
    // jab's own forward motion into the stop speed, stacking it every loop until it flies off stage.
    // a jab started straight out of a jab carries no momentum
    let is_jab_repeat = boma.is_status(*FIGHTER_STATUS_KIND_ATTACK)
        && boma.is_prev_status(*FIGHTER_STATUS_KIND_ATTACK);
    let mut is_stop_added = false;
    if !energy.update_flag && !is_jab_repeat && boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK, *FIGHTER_STATUS_KIND_ATTACK_100, *FIGHTER_STATUS_KIND_ATTACK_HI3, *FIGHTER_STATUS_KIND_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_LW3, *FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_THROW_KIRBY]) {
        let stop_energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) as *mut app::KineticEnergy;
        let main_speed = KineticModule::get_sum_speed3f(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        // claude code: grabs and throws whose animation moves them keep their run too. a flying throw doesn't keep a fall, which
        // would pull its leap down, and neither does a throw off an edge, whose gravity already has it
        let is_fall_dropped = boma.is_status(*FIGHTER_STATUS_KIND_THROW_KIRBY) || (boma.is_status(*FIGHTER_STATUS_KIND_THROW) && !is_ground);
        let speed_y = if is_fall_dropped { 0.0 } else { main_speed.y };
        lua_bind::KineticEnergy::reset_energy(stop_energy, *ENERGY_STOP_RESET_TYPE_GROUND, &Vector2f { x: main_speed.x, y: speed_y }, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, boma);
        lua_bind::KineticEnergy::enable(stop_energy);
        is_stop_added = true;
    }

    if is_2nd {
        let update_2nd: extern "C" fn(u64) = transmute(*vt.add(0x220 / 8));
        update_2nd(mm);
    } else {
        MotionModule::update_trans_move_speed(boma);
    }
    let trans_move_speed: extern "C" fn(&mut BattleObjectModuleAccessor) -> Vector3 = transmute(
        if is_2nd { MotionModule::trans_move_speed_2nd as *const () } else { MotionModule::trans_move_speed as *const () }
    );
    let trans = trans_move_speed(boma);
    let mut move_speed = PaddedVec2::new(trans.z(), trans.y());

    if energy.angle_intp_frames_remaining >= 1 {
        energy.angle_whole += (energy.angle_intp_end - energy.angle_whole) / energy.angle_intp_frames_remaining as f32;
        energy.angle_intp_frames_remaining -= 1;
    }
    if energy.angle_whole != 0.0 {
        let (x, y) = (move_speed.x, move_speed.y);
        move_speed.x = x * energy.angle_whole.cos() - y * energy.angle_whole.sin();
        move_speed.y = y * energy.angle_whole.cos() + x * energy.angle_whole.sin();
    }

    let lr = if matches!(reset_type, GroundTransLoop | GroundTransLoopGekikara | AirTransAngle | AirTransAngleSuperJumpPunch) {
        boma.lr()
    } else {
        energy.lr
    };
    move_speed.x *= lr * energy.speed_mul * energy.speed_mul_2nd.x;
    move_speed.y *= energy.speed_mul * energy.speed_mul_2nd.y;

    if boma.status_frame() == 0 {
        move_speed.x = if is_stop_added { 0.0 } else { energy.prev_speed.x };
    }

    energy.active_flag = matches!(reset_type, GroundTransLoop | GroundTransLoopGekikara | CliffTransGround | LadderMove | LadderTrans);
    if is_ground {
        energy.speed_limit = PaddedVec2::new(-1.0, 0.0);
    } else if is_ground_type {
        energy.speed_limit = PaddedVec2::new(-1.0, -1.0);
    }

    let speed = match reset_type {
        GroundTransLoop | GroundTransIgnoreNorm | AirTrans | AirTrans2nd => move_speed,
        GroundTrans if !is_ground => move_speed,
        GroundTrans => {
            let v = adjust_speed_for_ground_normal(Vector2 { vec: [move_speed.x, move_speed.y] }, boma);
            PaddedVec2::new(v.x(), v.y())
        }
        GroundTransLoopGekikara => {
            let some_rate = boma.get_float(0x1000009);
            let motion_rate = MotionModule::rate(boma);
            if some_rate != 0.0 && motion_rate / some_rate != 0.0 {
                PaddedVec2::new(move_speed.x * some_rate / motion_rate, move_speed.y * some_rate / motion_rate)
            } else {
                zero
            }
        }
        AirTransAngle => PaddedVec2::new(move_speed.x * energy.angle.cos() - move_speed.y * energy.angle.sin(), move_speed.y * energy.angle.cos() + move_speed.x * energy.angle.sin()),
        AirTransY => PaddedVec2::new(0.0, move_speed.y),
        AirTransAngleSuperJumpPunch => {
            let stick_x = boma.stick_x();
            let dir = boma.get_float(*FIGHTER_STATUS_SUPER_JUMP_PUNCH_WORK_FLOAT_CONST_DIR_STICK_X);
            if stick_x.abs() > dir {
                let interp = (stick_x.abs() - dir) / (1.0 - dir) * boma.get_float(*FIGHTER_STATUS_SUPER_JUMP_PUNCH_WORK_FLOAT_CONST_DIR_MUL);
                let new_angle = if stick_x <= 0.0 { interp.to_radians() } else { -interp.to_radians() };
                if energy.angle.abs() < new_angle.abs() {
                    energy.angle = new_angle;
                }
            }
            let angle = energy.angle;
            PaddedVec2::new(move_speed.x * angle.cos() - move_speed.y * energy.angle.sin(), move_speed.y * angle.cos() + move_speed.x * energy.angle.sin())
        }
        CliffTransIntp | CliffTrans | CliffTransGround => {
            let cliff_trans: extern "C" fn(u64) -> Vector4 = transmute(*vt.add(0x230 / 8));
            let v = cliff_trans(mm);
            let v = handle_cliff(boma, &Vector4f { x: v.x(), y: v.y(), z: v.z(), w: v.w() });
            let mul = if reset_type == CliffTransIntp { 1.0 / (boma.get_int(0x11000005) + 1) as f32 } else { 1.0 };
            PaddedVec2::new(v.x() * mul, v.y() * mul)
        }
        LadderMove => {
            let stick_y = boma.stick_y();
            let speed_y = if 0.5 > stick_y.abs() || stick_y.is_nan() {
                0.0
            } else if stick_y <= 0.0 {
                -boma.get_param_float("common", "ladder_speed_d_max") * MotionModule::rate(boma)
            } else {
                boma.get_param_float("common", "ladder_speed_u_max") * MotionModule::rate(boma)
            };
            PaddedVec2::new(0.0, speed_y)
        }
        LadderTrans => {
            let mut tra = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
            MotionModule::trans_tra(boma, &mut tra, true, true);
            let speed_y = boma.get_float(*FIGHTER_STATUS_LADDER_WORK_FLOAT_LADDER_END_Y) + tra.y - boma.get_float(*FIGHTER_STATUS_LADDER_WORK_FLOAT_LADDER_END_START_Y);
            WorkModule::add_float(boma, speed_y, *FIGHTER_STATUS_LADDER_WORK_FLOAT_LADDER_END_START_Y);
            PaddedVec2::new(0.0, speed_y)
        }
    };

    if is_ground && energy.update_flag && speed.x == 0.0 && energy.prev_speed.x == 0.0 {
        energy.set_and_process(zero, zero, speed, boma);
        return;
    }
    let from = if energy.update_flag {
        energy.prev_speed
    } else {
        energy.update_flag = true;
        energy.speed
    };
    energy.set_and_process(PaddedVec2::new(speed.x - from.x, speed.y - from.y), PaddedVec2::new(-1.0, -1.0), speed, boma);
}

// the parts of the control (stick) and stop (carried speed) energies that friction needs
#[repr(C)]
struct FrictionEnergy {
    _x0: [u8; 0x10],
    speed: PaddedVec2,
    _x20: [u8; 0x40],
    speed_brake: PaddedVec2,
    _x70: [u8; 0x30],
    stop_reset_type: i32,
}

// claude code: friction doubles for each 1.0 of speed above the fighter's max: run speed on ground, air speed in the air.
// at the max it is the fighter's own friction
unsafe fn overspeed_friction(energy: &FrictionEnergy, boma: &mut BattleObjectModuleAccessor) -> f32 {
    let max = if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND { "run_speed_max" } else { "air_speed_x_stable" };
    let excess = energy.speed.x.abs() - WorkModule::get_param_float(boma, hash40(max), 0);
    energy.speed_brake.x * excess.max(0.0).exp2()
}

// hdr: control energy update, which HDR also hooks to raise air friction (energy/control.rs)
#[skyline::hook(offset = 0x6d3630)]
unsafe fn control_update_divergence(energy: &mut FrictionEnergy, boma: &mut BattleObjectModuleAccessor) {
    let brake = energy.speed_brake;
    energy.speed_brake.x = overspeed_friction(energy, boma);
    original!()(energy, boma);
    energy.speed_brake = brake;
}

// hdr: stop energy update, which HDR also hooks to raise traction (energy/stop.rs). common statuses only, so specials keep
// their own slides, and only carried speed: shield and hit pushback have their own reset types
#[skyline::hook(offset = 0x6d6650)]
unsafe fn stop_update_divergence(energy: &mut FrictionEnergy, boma: &mut BattleObjectModuleAccessor) {
    let brake = energy.speed_brake;
    let is_carried = [*ENERGY_STOP_RESET_TYPE_GROUND, *ENERGY_STOP_RESET_TYPE_AIR, *ENERGY_STOP_RESET_TYPE_AIR_X_NORMAL_MAX,
        *ENERGY_STOP_RESET_TYPE_AIR_BRAKE, *ENERGY_STOP_RESET_TYPE_AIR_BRAKE_ALWAYS, *ENERGY_STOP_RESET_TYPE_RUN,
        *ENERGY_STOP_RESET_TYPE_RUN_BRAKE, *ENERGY_STOP_RESET_TYPE_CATCH_DASH].contains(&energy.stop_reset_type);
    if is_carried && StatusModule::status_kind(boma) < *FIGHTER_STATUS_KIND_SPECIAL_N {
        energy.speed_brake.x = overspeed_friction(energy, boma);
    }
    original!()(energy, boma);
    energy.speed_brake = brake;
}

// hdr: HDR's jump hooks (fighters/common/src/function_hooks/jumps.rs): full hop speed worked out from
// jump_y, and jumps reading the stick live. the jump speed caps are changed (run_speed_max)
#[skyline::hook(offset = 0x6d2194, inline)]
unsafe fn fullhop_initial_y_speed_hook(ctx: &mut skyline::hooks::InlineCtx) {
    let callable: extern "C" fn(u64, u64, u64) -> f32 = std::mem::transmute(ctx.registers[8].x());
    let work_module = ctx.registers[0].x();
    let jump_y = callable(work_module, smash::hash40("jump_y"), 0);
    let gravity = callable(work_module, smash::hash40("air_accel_y"), 0);
    let initital_jump_vel = (jump_y * gravity * 2.0).sqrt() + (0.5 * gravity);
    ctx.registers_f[0].set_s(initital_jump_vel)
}

// the read's answer is the stick now, not the one the jump kept
unsafe fn read_stick_live(ctx: &mut skyline::hooks::InlineCtx) {
    let control_module = ctx.registers[0].x();
    let boma = *(control_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let left_stick_x = (*boma).left_stick_x();
    ctx.registers_f[0].set_s(left_stick_x)
}

// the read's answer is the fighter's run speed, not their jump speed cap
unsafe fn cap_at_run_speed(ctx: &mut skyline::hooks::InlineCtx) {
    let callable: extern "C" fn(u64, u64, u64) -> f32 = std::mem::transmute(ctx.registers[8].x());
    let run_speed_max = callable(ctx.registers[0].x(), smash::hash40("run_speed_max"), 0);
    ctx.registers_f[0].set_s(run_speed_max)
}

// jump stick x, first read: read live
#[skyline::hook(offset = 0x6ce6d8, inline)]
unsafe fn jump1_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// jump speed cap, first read: run_speed_max
#[skyline::hook(offset = 0x6ce70c, inline)]
unsafe fn jump1_jump_speed_x_max_hook(ctx: &mut skyline::hooks::InlineCtx) {
    cap_at_run_speed(ctx);
}

// jump stick x, second read: read live
#[skyline::hook(offset = 0x6d19c4, inline)]
unsafe fn jump2_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// jump speed cap, second read: run_speed_max
#[skyline::hook(offset = 0x6d19f8, inline)]
unsafe fn jump2_jump_speed_x_max_hook(ctx: &mut skyline::hooks::InlineCtx) {
    cap_at_run_speed(ctx);
}

// jump stick x, third read: read live
#[skyline::hook(offset = 0x6d1b10, inline)]
unsafe fn jump3_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// jump speed cap, third read: run_speed_max
#[skyline::hook(offset = 0x6d1b44, inline)]
unsafe fn jump3_jump_speed_x_max_hook(ctx: &mut skyline::hooks::InlineCtx) {
    cap_at_run_speed(ctx);
}

// jump stick x, fourth read: read live
#[skyline::hook(offset = 0x6d0454, inline)]
unsafe fn jump4_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// jump speed cap, fourth read: run_speed_max
#[skyline::hook(offset = 0x6d04e4, inline)]
unsafe fn jump4_jump_speed_x_max_hook(ctx: &mut skyline::hooks::InlineCtx) {
    cap_at_run_speed(ctx);
}

// aerial jump: stick x read live
#[skyline::hook(offset = 0x6ce7d0, inline)]
unsafe fn jump_aerial_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// second aerial jump read: stick x read live
#[skyline::hook(offset = 0x6d05cc, inline)]
unsafe fn jump_aerial_2_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// third aerial jump read: stick x read live
#[skyline::hook(offset = 0x6d117c, inline)]
unsafe fn jump_aerial_3_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// fourth aerial jump read: stick x read live
#[skyline::hook(offset = 0x6ce28c, inline)]
unsafe fn jump_aerial_4_stick_x_hook(ctx: &mut skyline::hooks::InlineCtx) {
    read_stick_live(ctx);
}

// momentum transfer: jumps and aerials carry ground speed into the air

// hdr: based on HDR's momentum transfer (fighters/common/src/function_hooks/momentum_transfer.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_AttackAir)]
pub unsafe fn status_pre_AttackAir(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_JUMP_NO_LIMIT_ONCE);
    original!()(fighter)
}

// collision hooks: ECB measuring, ground landing checks and the BattleObjectSlow link

// claude code: links the game's BattleObjectSlow singleton directly (same way smash_rs links
// its singletons); no existing crate exposes this one
extern "C" {
    #[link_name = "_ZN3lib9SingletonIN3app16BattleObjectSlowEE9instance_E"]
    static BATTLE_OBJECT_SLOW: *mut smash::app::BattleObjectSlow;
}

// hdr: the four ECB and landing hooks below are HDR's (fighters/common/src/function_hooks/collision.rs),
// lightly changed
#[skyline::hook(offset = 0x45f440)]
unsafe fn ground_module_ecb_point_calc_hook(ground_module: u64, param_1: *mut *mut Hash40, param_2: *mut f32, param_3: *mut f32, param_4: *mut f32, param_5: *mut f32, param_6: u32) {
    let boma = *((ground_module + 0x20) as *mut *mut BattleObjectModuleAccessor);
    if (*boma).is_fighter() { VarModule::on_flag((*boma).object(), vars::common::instance::IS_GETTING_POSITION_FOR_ECB); }
    call_original!(ground_module, param_1, param_2, param_3, param_4, param_5, 1);
    if (*boma).is_fighter() {
        VarModule::off_flag((*boma).object(), vars::common::instance::IS_GETTING_POSITION_FOR_ECB);
        VarModule::set_float((*boma).object(), vars::common::instance::ECB_BOTTOM_Y_OFFSET, *param_3);
        let ecb_center_y_offset = ((*param_5 - *param_3) / 2.0) + *param_3;
        VarModule::set_float((*boma).object(), vars::common::instance::ECB_CENTER_Y_OFFSET, ecb_center_y_offset);
    }
    if !(*boma).is_fighter()
    || VarModule::is_flag((*boma).object(), vars::common::status::DISABLE_ECB_SHIFT)
    || (*boma).is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DEMO,
        *FIGHTER_STATUS_KIND_ENTRY,
        *FIGHTER_STATUS_KIND_CAPTURE_PULLED,
        *FIGHTER_STATUS_KIND_CAPTURE_WAIT,
        *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE,
        *FIGHTER_STATUS_KIND_THROWN])
    || !(*boma).is_situation(*SITUATION_KIND_AIR)
    || (*boma).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_FRAME_IN_AIR) < 9 {
        *param_3 = 0.0;
    }

    if (*boma).is_fighter()
    && !StopModule::is_stop(boma) {
        let total_y_speed = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_ALL) - KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_GROUND);
        if (*boma).is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR) || (
            (*boma).is_status_one_of(&[
                *FIGHTER_STATUS_KIND_DAMAGE_FLY,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_JUMP_BOARD,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
                *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR
            ]) && (*boma).status_frame() > 1 
        ) {
            if total_y_speed > 0.0 {
                GroundModule::set_passable_check(boma, true);
            } else {
                GroundModule::set_passable_check(boma, false);
            }
        }
    }
}

// joint position lookup: while the ECB is being measured, returns the position
// without the offset so the ECB follows the body
#[skyline::hook(offset = 0x48fc60)]
unsafe fn model_module_joint_global_position_with_offset_hook(model_module: u64, bone: Hash40, param_3: *mut Vector3f, param_4: *mut Vector3f, param_5: bool) {
    let boma = *(model_module as *mut *mut BattleObjectModuleAccessor).add(1);
    if (*boma).is_fighter()
    && VarModule::is_flag((*boma).object(), vars::common::instance::IS_GETTING_POSITION_FOR_ECB)
    && bone == Hash40::new("trans") {
        return;
    }
    call_original!(model_module, bone, param_3, param_4, param_5);
}

// landing check: decides whether a fighter touching a ground line lands on it
#[skyline::hook(offset = 0x53fe50)]
unsafe fn groundcollision__processgroundcollisioninfo_check_landing(groundcollisioninfo: *mut f32, groundcollision: u64) {
    let groundcollisionline = *((groundcollision + 0x320) as *mut u64) as *mut GroundCollisionLine;
    let groundcollisionline_next = *(groundcollisionline as *mut *mut GroundCollisionLine);
    let vertex_1_y = *(((groundcollisionline_next as u64) + 0x24) as *mut f32);
    let vertex_2_y = *(((groundcollisionline_next as u64) + 0x34) as *mut f32);
    let touch_pos_y = (vertex_1_y + vertex_2_y) / 2.0;
    let flags = *(groundcollisioninfo.add(0x5d8 / 4) as *mut u32);
    let is_fighter = flags >> 0x1b & 1 == 0;
    let is_item = flags >> 0xa & 1 == 0;
    let situation_kind = *(groundcollisioninfo.add(0x5a0 / 4) as *mut i32);
    let prev_pos_y = *groundcollisioninfo.add(0x4c4 / 4);
    let pos_y = *groundcollisioninfo.add(0x634 / 4);
    let prev_ecb_offset_y = *groundcollisioninfo.add(0x424 / 4);
    let ecb_offset_y = *groundcollisioninfo.add(0x3d4 / 4);

    if !is_fighter
    && !is_item
    && situation_kind == 2
    && (prev_ecb_offset_y == 0.0 && ecb_offset_y != 0.0)
    && (prev_pos_y + prev_ecb_offset_y) >= (pos_y + ecb_offset_y)
    && (pos_y + ecb_offset_y) <= touch_pos_y {
        *groundcollisioninfo.add(0x420 / 4) = *groundcollisioninfo.add(0x3d0 / 4);
        *groundcollisioninfo.add(0x424 / 4) = *groundcollisioninfo.add(0x3d4 / 4);
        *((groundcollision + 0x39f) as *mut bool) = true;
    } else {
        *((groundcollision + 0x39f) as *mut bool) = false;
    };

    call_original!(groundcollisioninfo, groundcollision);

    let prev_touch_pos_y = *groundcollisioninfo.add(0x1A4 / 4);
    let touch_pos_y = *groundcollisioninfo.add(0xB4 / 4);
    let ecb_offset_y = *groundcollisioninfo.add(0x3d4 / 4);

    if is_fighter
    && prev_touch_pos_y == 0.0
    && touch_pos_y != 0.0
    && ecb_offset_y != 0.0
    && lua_bind::BattleObjectSlow::is_adjust(BATTLE_OBJECT_SLOW) {
        let object_kind = *(groundcollisioninfo.add(0x3ac / 4) as *mut i32);
        if object_kind == *WEAPON_KIND_PICKEL_TROLLEY { return };
        *groundcollisioninfo.add(0x634 / 4) = touch_pos_y;
        *groundcollisioninfo.add(0x3d4 / 4) = 0.0;
    }
}

// landing check helper: finds the ground line the ECB lands on, if any
#[skyline::hook(offset = 0x52d920)]
unsafe fn groundcollision__processgroundcollisioninfo_check_landing_sub(groundcollision: u64, arg2: *mut u64, prev_ecb_bottom_pos: *mut Vector2f, ecb_bottom_translation: *mut Vector2f, arg5: u64, arg6: u64, arg7: *mut u64) -> *mut GroundCollisionLine {
    if *((groundcollision + 0x39f) as *mut bool) {
        return 0 as *mut GroundCollisionLine;
    }
    call_original!(groundcollision, arg2, prev_ecb_bottom_pos, ecb_bottom_translation, arg5, arg6, arg7)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_pre_AttackAir
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    skyline::install_hooks!(
        motion_update,
        control_update_divergence,
        stop_update_divergence
    );
    unsafe {
        skyline::patching::Patch::in_text(0x6d2194).nop();
        skyline::patching::Patch::in_text(0x6ce6d8).nop();
        skyline::patching::Patch::in_text(0x6d19c4).nop();
        skyline::patching::Patch::in_text(0x6d1b10).nop();
        skyline::patching::Patch::in_text(0x6d0454).nop();
        skyline::patching::Patch::in_text(0x6ce7d0).nop();
        skyline::patching::Patch::in_text(0x6d05cc).nop();
        skyline::patching::Patch::in_text(0x6d117c).nop();
        skyline::patching::Patch::in_text(0x6ce28c).nop();
        skyline::patching::Patch::in_text(0x6ce70c).nop();
        skyline::patching::Patch::in_text(0x6d19f8).nop();
        skyline::patching::Patch::in_text(0x6d1b44).nop();
        skyline::patching::Patch::in_text(0x6d04e4).nop();
    }
    skyline::install_hooks!(
        fullhop_initial_y_speed_hook,
        jump1_stick_x_hook,
        jump1_jump_speed_x_max_hook,
        jump2_stick_x_hook,
        jump2_jump_speed_x_max_hook,
        jump3_stick_x_hook,
        jump3_jump_speed_x_max_hook,
        jump4_stick_x_hook,
        jump4_jump_speed_x_max_hook,
        jump_aerial_stick_x_hook,
        jump_aerial_2_stick_x_hook,
        jump_aerial_3_stick_x_hook,
        jump_aerial_4_stick_x_hook,
    );
    skyline::install_hooks!(
        groundcollision__processgroundcollisioninfo_check_landing,
        groundcollision__processgroundcollisioninfo_check_landing_sub,
        ground_module_ecb_point_calc_hook,
        model_module_joint_global_position_with_offset_hook
    );
}
