// Luma: the custom specials' scripts, and the cleanup when one is cut short.

use super::*;
use config::Special;

mod acmd;

// Luma Warp and Guardian Luma: shows Luma, makes it hittable and resets its size once it leaves the move
unsafe extern "C" fn custom_cleanup(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if (*boma).status_frame() > 1 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    let last = StatusModule::prev_status_kind(boma, 0);
    let warp = [*WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_SHOOT, *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_END];
    if config::custom_number(boma, Special::Neutral) == 2 && warp.contains(&last) && !warp.contains(&status) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }
    if config::custom_number(boma, Special::Down) == 3
    && last == *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_LW
    && status != *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_LW {
        PostureModule::init_scale(boma);
    }
}

// installs this file's hooks
pub fn install() {
    let agent = &mut config::agent("rosetta_tico");
    acmd::install(agent);
    agent.on_line(Main, custom_cleanup);
    agent.install();
}
