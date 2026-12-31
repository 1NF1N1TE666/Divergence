// Mega Man's Crash Bomber article. Danger Wrap is a Dionysus clone of it (article_clones.rs): it sticks and goes off like
// the bomb does, but floats up, and goes off where its flight ends

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// Danger Wrap's flight: forward at its own speed, up faster and faster. the bomb's own init holds its climb at 0
unsafe extern "C" fn fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let rise = WorkModule::get_param_float(boma, hash40("param_crashbomb"), hash40("accel_y"));
    let rise_max = WorkModule::get_param_float(boma, hash40("param_crashbomb"), hash40("speed_y_max"));
    sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, rise);
    sv_kinetic_energy!(set_limit_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, rise_max);
    MotionModule::change_motion(boma, Hash40::new("fly"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(fly_loop as *const () as _))
}

// goes off at the end of its flight, or on the ground, a wall or a ceiling. a foe it touches is the game's to handle
unsafe extern "C" fn fly_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 || GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        weapon.change_status(WEAPON_ROCKMAN_CRASHBOMB_STATUS_KIND_EXPLODE.into(), false.into());
    }
    0.into()
}

// makes the clone and installs its scripts and status
pub fn install() {
    article_clones::register(*FIGHTER_KIND_ROCKMAN, "rockman", *WEAPON_KIND_ROCKMAN_CRASHBOMB, Special::Side, &[(3, "dangerwrap")]);

    let agent = &mut config::agent("rockman_dangerwrap");
    acmd::install(agent);
    agent.status(Main, *WEAPON_ROCKMAN_CRASHBOMB_STATUS_KIND_FLY, fly_main);
    agent.install();
}
