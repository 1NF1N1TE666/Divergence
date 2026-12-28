use super::*;
use globals::*;
use config::Special;

// claude code: Explosive Flame (Sm4sh custom N2). Ultimate made it Palutena's side special, so the neutral
// input plays the side special's own statuses whole (config::copy_status): Ultimate's scripts, motion,
// article and param_special_s, untouched
pub unsafe fn explosive_flame(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_N);
}

// the stick past this, the way she faces, is a flick
const FLICK_STICK: f32 = 0.8;

// opff: Explosive Flame's far version. Ultimate picks it from the side special's flick input, which a neutral
// input never has, so a flick forward during the startup (before the flame comes out on frame 22) asks for it
pub unsafe extern "C" fn flame_flick(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N
    || config::custom_number(boma, Special::Neutral) != 2
    || MotionModule::frame(boma) >= 21.0 {
        return;
    }
    if ControlModule::get_stick_x(boma) * PostureModule::lr(boma) >= FLICK_STICK {
        WorkModule::on_flag(boma, *FIGHTER_PALUTENA_STATUS_SPECIAL_S_FLAG_SMASH);
    }
}
