use super::*;
use globals::*;
use config::Special;

unsafe extern "C" fn thunder_burst_motion(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Down) != 2 || StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_LW {
        return;
    }
    let motion = MotionModule::motion_kind(boma);
    if (motion != hash40("special_lw") && motion != hash40("special_air_lw")) || MotionModule::frame(boma) < 19.95 {
        return;
    }
    WorkModule::set_int64(boma, hash40("special_lw_hit"), *FIGHTER_PIKACHU_INSTANCE_WORK_ID_INT_GROUND_MOT);
    WorkModule::set_int64(boma, hash40("special_air_lw_hit"), *FIGHTER_PIKACHU_INSTANCE_WORK_ID_INT_AIR_MOT);
    let hit = if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND { Hash40::new("special_lw_hit") } else { Hash40::new("special_air_lw_hit") };
    MotionModule::change_motion(boma, hit, 0.0, 1.0, false, 0.0, false, false);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, thunder_burst_motion);
}
