// Villager's per-frame code: the balloon customs.

use super::*;
use globals::*;
use config::Special;

// claude code: Extreme Balloon Trip (up B custom 2). Ultimate has no fighter status for popped balloons
// (FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_BURST has no script, so entering it softlocks Villager).
// Ultimate's own statuses run instead:
// - attack button: Ultimate's SPECIAL_HI_DETACH runs as is (balloons float off, short delay, then special fall).
//   On its first frame his rise is set to the custom's burst_speed_y (Sm4sh's pop).
// - attack button or landing: the balloons float off in DETACH; balloon/mod.rs bursts them (c2 burst script explodes)
//   when their life runs out or when Villager uses up special again (Sm4sh).
unsafe extern "C" fn extreme_balloons(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::custom_number(boma, Special::Up) != 2
    || boma.status_frame() > 0
    || !boma.is_status(*FIGHTER_MURABITO_STATUS_KIND_SPECIAL_HI_DETACH) {
        return;
    }
    let speed_y = WorkModule::get_param_float(boma, hash40("param_special_hi"), hash40("burst_speed_y"));
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, speed_y);
}

// claude code: Balloon High Jump (up B custom 3) gets 2 balloons. SpecialHi main_loop makes the 2nd balloon only when
// FLOAT_SPECIAL_HI_FRAME (flight frames left, reset in native code) is above armr1_bend_frame_ext. Before the start flag
// (anim frame 8) the frames are held high so both balloons spawn, then set to 0 so the move ends in SPECIAL_HI_END
// with no balloon flight (Sm4sh limit_frame 0).
const HIGH_JUMP_HOLD: f32 = 10000.0;

// gives Balloon High Jump 2 balloons and no flight time
unsafe extern "C" fn high_jump_balloons(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::custom_number(boma, Special::Up) != 3 {
        return;
    }
    let frames = *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_FRAME;
    let before_start = boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_HI) && MotionModule::frame(boma) < 8.0;
    let after_start = !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_HI) || MotionModule::frame(boma) >= 9.0;
    if before_start {
        WorkModule::set_float(boma, HIGH_JUMP_HOLD, frames);
    } else if after_start && WorkModule::get_float(boma, frames) >= HIGH_JUMP_HOLD - 1.0 {
        WorkModule::set_float(boma, 0.0, frames);
    }
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.on_line(Main, extreme_balloons);
    agent.on_line(Main, high_jump_balloons);
}
