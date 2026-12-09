use super::*;
use globals::*;
use config::Special;

// claude code: Celestial Firework (Sm4sh down custom 3). A pose (Sm4sh's special_lw3 / special_air_lw3 motions,
// 60 frames at rate 1.2 in acmd/specials.rs) that fires a rising firework on frame 12 (firework/mod.rs).
// Startup speed: 1NF1N1TE's sheet group 16 (Down B), Custom2 column, rows 46-48
pub unsafe fn celestial_firework(fighter: &mut L2CFighterCommon) {
    own_status(fighter, Special::Down, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_special_pre as *const (), firework_main as *const (), firework_end as *const ());
}

// x0.7 across (row 46), x0.6 up and down (row 47), then +0.6 up in the air (row 48)
const START_MUL_X: f32 = 0.7;
const START_MUL_Y: f32 = 0.6;
const START_ADD_Y: f32 = 0.6;

// true on the ground
unsafe fn grounded(fighter: &mut L2CFighterCommon) -> bool {
    fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND
}

// pose motion and speeds for the situation (Lightweight's pose). inherit: keep the frame and speeds (walked off or landed mid-pose)
unsafe fn pose(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let motion = if ground {"special_lw3"} else {"special_air_lw3"};
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP} else {*GROUND_CORRECT_KIND_AIR}));
    if inherit {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    }
    let (vx, vy) = speed(fighter);
    let (vx, vy) = if inherit {(vx, vy)} else {(vx * START_MUL_X, vy * START_MUL_Y + if ground {0.0} else {START_ADD_Y})};
    if ground {
        let brake = WorkModule::get_param_float(boma, hash40("ground_brake"), 0);
        stop_energy(fighter, vx, 0.0, brake, 0.0, 0.0);
    } else {
        let brake = WorkModule::get_param_float(boma, hash40("air_brake_x"), 0);
        let gravity = WorkModule::get_param_float(boma, hash40("air_accel_y"), 0);
        let fall = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
        stop_energy(fighter, vx, vy, brake, gravity, fall);
    }
}

// status main: pose for the situation, then the loop
unsafe extern "C" fn firework_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    pose(fighter, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(firework_main_loop as *const () as _))
}

// status main loop: the pose, then wait or fall when it ends
unsafe extern "C" fn firework_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma) {
        pose(fighter, true);
    }
    if MotionModule::is_end(boma) {
        let next = if grounded(fighter) {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL};
        fighter.change_status(next.into(), false.into());
    }
    0.into()
}

// the startup intangibility (acmd) ends with the status, even when she is hit out of it
unsafe extern "C" fn firework_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
    0.into()
}
