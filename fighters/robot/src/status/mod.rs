// Fire Gyro's and Slip Gyro's charge, kept on its looping animation
use super::*;
use globals::*;

// claude code: swaps in the charge's exec for a gyro custom
pub unsafe fn gyro_hold(fighter: &mut L2CFighterCommon) {
    config::custom_status(fighter, Special::Down, *FIGHTER_ROBOT_STATUS_KIND_SPECIAL_LW_HOLD, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, gyro_hold_exec as *const ());
}

// claude code: the game's exec (it adds the charge), then the charge animation if R.O.B. is not playing it, or if it stopped
unsafe extern "C" fn gyro_hold_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    let exec = config::unswapped_status(fighter, *FIGHTER_ROBOT_STATUS_KIND_SPECIAL_LW_HOLD, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS);
    let exec: unsafe extern "C" fn(&mut L2CFighterCommon) -> L2CValue = std::mem::transmute(exec.get_ptr());
    let result = exec(fighter);
    let boma = fighter.module_accessor;
    let (playing, rate) = (MotionModule::motion_kind(boma), MotionModule::rate(boma));
    if playing != hash40("special_lw_hold") && playing != hash40("special_air_lw_hold") {
        crate::log(&format!("[Divergence] gyro charge: was on motion {:#x}", playing));
        let hold = if fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND { "special_lw_hold" } else { "special_air_lw_hold" };
        MotionModule::change_motion(boma, Hash40::new(hold), 0.0, 1.0, false, 0.0, false, false);
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_GYRO_FLAG_CONTINUE_MOT);
    } else if rate == 0.0 {
        crate::log("[Divergence] gyro charge: motion rate was 0");
        MotionModule::set_rate(boma, 1.0);
    }
    result
}

pub fn install(agent: &mut Agent) {}
