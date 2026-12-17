use super::*;
use globals::*;
use config::Special;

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

const HIGH_JUMP_HOLD: f32 = 10000.0;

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

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, extreme_balloons);
    agent.on_line(Main, high_jump_balloons);
}
