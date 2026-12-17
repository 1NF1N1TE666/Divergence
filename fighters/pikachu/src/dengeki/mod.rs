use super::*;
use config::Special;

mod acmd;

unsafe extern "C" fn thunder_shock_end(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let life_out = (*boma).status_frame() > 0 && WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 1;
    if config::custom_number(boma, Special::Neutral) != 3 || !life_out {
        return;
    }
    AttackModule::clear_all(boma);
    EFFECT_OFF_KIND(weapon, Hash40::new("pikachu_dengeki"), false, true);
    notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
}

pub fn install() {
    let agent = &mut config::agent("pikachu_dengeki");
    acmd::install(agent);
    agent.on_line(Main, thunder_shock_end);
    agent.install();
}
