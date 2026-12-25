use super::*;
use globals::*;
use config::Special;

// claude code: Celestial Firework (Sm4sh down custom 3). A pose (Sm4sh's special_lw3 / special_air_lw3 motions,
// 60 frames at rate 1.2 in acmd/specials.rs) that fires a rising firework on frame 12 (firework/mod.rs).
// Startup speed: 1NF1N1TE's sheet group 16 (Down B), Custom2 column, rows 46-48
pub unsafe fn celestial_firework(fighter: &mut L2CFighterCommon) {
    config::own_status(fighter, Special::Down, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_special_pre as *const (), firework_main as *const (), firework_end as *const ());
}

// x0.7 across (row 46), x0.6 up and down (row 47), then +0.6 up in the air (row 48)
const START_MUL_X: f32 = 0.7;
const START_MUL_Y: f32 = 0.6;
const START_ADD_Y: f32 = 0.6;

// status main: pose for the situation, then the loop
unsafe extern "C" fn firework_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    // pose motion and speeds for the situation (Lightweight's pose). inherit: keep the frame and speeds (walked off or landed mid-pose)
    start_pose(fighter, "special_lw3", "special_air_lw3", false);
    let (vx, vy) = speed(fighter);
    let (vx, vy) = (vx * START_MUL_X, vy * START_MUL_Y + START_ADD_Y);
    own_physics(fighter, vx, vy);
    fighter.sub_shift_status_main(L2CValue::Ptr(firework_main_loop as *const () as _))
}

// status main loop: the pose, then wait or fall when it ends
unsafe extern "C" fn firework_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if is_situation_changed(boma) {
        // pose motion and speeds for the situation (Lightweight's pose). inherit: keep the frame and speeds (walked off or landed mid-pose)
        start_pose(fighter, "special_lw3", "special_air_lw3", true);
        let (vx, vy) = speed(fighter);
        own_physics(fighter, vx, vy);
    }
    if MotionModule::is_end(boma) {
        wait_or_fall(fighter);
    }
    0.into()
}

// the startup intangibility (acmd) ends with the status, even when she is hit out of it
unsafe extern "C" fn firework_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
    0.into()
}
