// Wii Fit Trainer's sun: installs its scripts, and handles Sweeping Sun Salutation's blue sun where the game handles its own.

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// clears the blue sun, the game only knows the yellow one's name
unsafe fn clear_blue_sun(weapon: &mut L2CWeaponCommon) {
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("wiifit_taiyo_bullet_blue"), true, true);
}

// the size of the blue shot's rays: full on a full charge, smaller with the ball below it
pub unsafe fn shot_scale(boma: *mut BattleObjectModuleAccessor) -> f32 {
    WorkModule::get_float(boma, *WEAPON_WIIFIT_SUNBULLET_INSTANCE_WORK_ID_FLOAT_SHOOT_SCALE) / VarModule::get_float((*boma).object(), vars::wiifit::tuning::FULL)
}

// flight start: the game makes the yellow shot here, so the blue one takes its place before it is drawn
unsafe extern "C" fn shoot_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let result = smashline::original_status(Main, weapon, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_SHOOT)(weapon);
    let boma = weapon.module_accessor;
    if !WorkModule::is_flag(boma, *WEAPON_WIIFIT_SUNBULLET_INSTANCE_WORK_ID_FLAG_GROUND_TOUCH) {
        EffectModule::kill_kind(boma, Hash40::new("wiifit_taiyo_shot"), true, true);
        let shot = EffectModule::req_follow(boma, Hash40::new("wiifit_taiyo_shot_blue"), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), shot_scale(boma), true, *EFFECT_SUB_ATTRIBUTE_CONCLUDE_STATUS as u32, 0, -1, 0, 0, false, false);
        WorkModule::set_int(boma, shot as i32, *WEAPON_WIIFIT_SUNBULLET_INSTANCE_WORK_ID_INT_EFFECT_ID_SHOT);
    }
    result
}

// charge end: the same test as the game's, a charge cut off on its first frame
unsafe extern "C" fn hold_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    if weapon.global_table[0xe].get_i32() == 0 {
        clear_blue_sun(weapon);
    }
    smashline::original_status(End, weapon, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_HOLD)(weapon)
}

// flight end
unsafe extern "C" fn shoot_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    clear_blue_sun(weapon);
    smashline::original_status(End, weapon, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_SHOOT)(weapon)
}

// installs this file's scripts and hooks
pub fn install() {
    clones::register(*FIGHTER_KIND_WIIFIT, "wiifit", *WEAPON_KIND_WIIFIT_SUNBULLET, Special::Neutral, &[(2, "sunbullet_c2"), (3, "sunbullet_c3"), (4, "sunbullet_c4"), (5, "sunbullet_c5"), (6, "sunbullet_c6"), (7, "sunbullet_c7")]);

    let agent = &mut config::agent("wiifit_sunbullet_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("wiifit_sunbullet_c3");
    acmd::install_c3(agent);
    agent.status(Main, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_SHOOT, shoot_main);
    agent.status(End, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_HOLD, hold_end);
    agent.status(End, *WEAPON_WIIFIT_SUNBULLET_STATUS_KIND_SHOOT, shoot_end);
    agent.install();

    let agent = &mut config::agent("wiifit_sunbullet_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("wiifit_sunbullet_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("wiifit_sunbullet_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("wiifit_sunbullet_c7");
    acmd::install_c7(agent);
    agent.install();
}
