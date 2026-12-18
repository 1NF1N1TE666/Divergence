// Pikachu's air Thunder Jolt article: its scripts, and Thunder Shock's flight along the floor.

use super::*;
use config::Special;

mod acmd;

// vanilla's main, with Thunder Shock on its own loop
unsafe extern "C" fn regular_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if config::custom_number(boma, Special::Neutral) != 3 {
        return smashline::original_status(Main, weapon, *WEAPON_PIKACHU_DENGEKIDAMA_STATUS_KIND_REGULAR)(weapon);
    }
    MotionModule::change_motion(boma, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(thunder_shock_main_loop as *const () as _))
}

// vanilla's loop, but only a wall or ceiling turns the ball into the ground jolt. on a floor it flies on to its burst
unsafe extern "C" fn thunder_shock_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let wall = [*GROUND_TOUCH_FLAG_LEFT, *GROUND_TOUCH_FLAG_RIGHT, *GROUND_TOUCH_FLAG_UP].iter()
        .any(|side| GroundModule::is_touch(boma, *side as u32));
    if wall && !StatusModule::is_changing(boma) {
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x18b78d41a0));
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
    } else if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 {
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
    }
    0.into()
}

// installs this file's scripts and status
pub fn install() {
    let agent = &mut config::agent("pikachu_dengekidama");
    acmd::install(agent);
    agent.status(Main, *WEAPON_PIKACHU_DENGEKIDAMA_STATUS_KIND_REGULAR, regular_main);
    agent.install();
}
