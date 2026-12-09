// Bowser's fire breath article: the Fire Shot custom's status code.

use super::*;
use config::Special;

mod acmd;

// Fire Shot (neutral B custom 2), from HDR's koopa breath fireball (fighters/koopa/src/breath/status.rs):
// the fireball keeps its launch speed (no accel, no speed cap) for its whole life.
unsafe extern "C" fn breath_move_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let ret = smashline::original_status(Main, weapon, *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE)(weapon);
    if config::custom_number(weapon.module_accessor, Special::Neutral) == 2 {
        sv_kinetic_energy!(set_stable_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
        sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    }
    ret
}

// Fire Shot's end, from HDR's breath main loop + effect_end: the following fire fades and a fire burst
// is left where the fireball dies (last life frame or touching the floor/wall)
unsafe extern "C" fn fire_shot_end(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if config::custom_number(boma, Special::Neutral) != 2
    || StatusModule::status_kind(boma) != *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE {
        return;
    }
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) != 1
    && !GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        return;
    }
    EFFECT_OFF_KIND(weapon, Hash40::new("koopa_breath_m_fire"), false, false);
    EFFECT_OFF_KIND(weapon, Hash40::new("sys_damage_fire_fly"), false, false);
    let lr = PostureModule::lr(boma);
    let pos = *PostureModule::pos(boma);
    EffectModule::req(boma, Hash40::new("sys_damage_fire"), &Vector3f::new(pos.x + 4.0 * lr, pos.y, pos.z), &Vector3f::zero(), 2.0, 0, -1, false, 0);
}

// installs this file's hooks
pub fn install() {
    let agent = &mut config::agent("koopa_breath");
    acmd::install(agent);
    agent.status(Main, *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE, breath_move_main);
    agent.on_line(Main, fire_shot_end);
    agent.install();
}
