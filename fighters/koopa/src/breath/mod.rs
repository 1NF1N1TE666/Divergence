// Bowser's flames article: its custom clones (article_clones.rs), and Fire Shot's and Fireball Cannon's flight

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// Fire Shot (neutral B custom 2), from HDR's koopa breath fireball (fighters/koopa/src/breath/status.rs):
// the fireball keeps its launch speed (no accel, no speed cap) for its whole life.
unsafe extern "C" fn breath_move_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let ret = smashline::original_status(Main, weapon, *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE)(weapon);
    sv_kinetic_energy!(set_stable_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
    sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    ret
}

// Fire Shot and Fireball Cannon end in a puff of fire instead of blinking out
unsafe extern "C" fn fireball_end(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if StatusModule::status_kind(boma) != *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE {
        return;
    }
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) != 1
    && !GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        return;
    }
    EFFECT_OFF_KIND(weapon, Hash40::new("koopa_breath_m_fire"), false, false);
    EFFECT_OFF_KIND(weapon, Hash40::new("sys_damage_fire_fly"), false, false);
    EFFECT_OFF_KIND(weapon, Hash40::new("koopa_breath"), false, false);
    let lr = PostureModule::lr(boma);
    let pos = *PostureModule::pos(boma);
    EffectModule::req(boma, Hash40::new("sys_damage_fire"), &Vector3f::new(pos.x + 4.0 * lr, pos.y, pos.z), &Vector3f::zero(), 2.0, 0, -1, false, 0);
}

pub fn install() {
    article_clones::register(*FIGHTER_KIND_KOOPA, "koopa", *WEAPON_KIND_KOOPA_BREATH, Special::Neutral, &[(2, "breath_c2"), (3, "breath_c3"), (4, "breath_c4"), (5, "breath_c5")]);

    let agent = &mut config::agent("koopa_breath_c2");
    acmd::install_c2(agent);
    agent.status(Main, *WEAPON_KOOPA_BREATH_STATUS_KIND_MOVE, breath_move_main);
    agent.on_line(Main, fireball_end);
    agent.install();

    let agent = &mut config::agent("koopa_breath_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("koopa_breath_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("koopa_breath_c5");
    acmd::install_c5(agent);
    agent.on_line(Main, fireball_end);
    agent.install();
}
