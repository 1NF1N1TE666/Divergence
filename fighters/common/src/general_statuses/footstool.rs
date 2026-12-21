// footstools: an airborne foe drifts but can't act until they land in the grounded reaction, which lasts LAG_FRAME frames
use super::*;

// frames a grounded foe is stuck for: the crouch and the rise together
const LAG_FRAME: f32 = 60.0;

// claude code: plays the crouch and the rise at the one rate that fits both in LAG_FRAME. the rise ends at its cancel frame
unsafe fn set_lag_rate(fighter: &mut L2CFighterCommon, crouch: Hash40, rise: Hash40) {
    let boma = fighter.module_accessor;
    let mut rise_frame = FighterMotionModuleImpl::get_cancel_frame(boma, rise, true);
    if rise_frame <= 0.0 {
        rise_frame = MotionModule::end_frame_from_hash(boma, rise);
    }
    let length = MotionModule::end_frame_from_hash(boma, crouch) + rise_frame;
    if length > 0.0 {
        MotionModule::set_rate(boma, length / LAG_FRAME);
    }
}

// grounded crouch: standard lag
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamage)]
unsafe fn status_TreadDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    set_lag_rate(fighter, Hash40::new("step_pose"), Hash40::new("step_pose_back"));
    ret
}

// grounded rise: standard lag
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamageRv)]
unsafe fn status_TreadDamageRv(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    set_lag_rate(fighter, Hash40::new("step_pose"), Hash40::new("step_pose_back"));
    ret
}

// Piranha Plant's crouch in the pot: standard lag
unsafe extern "C" fn packun_squat_tread_damage_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE)(fighter);
    set_lag_rate(fighter, Hash40::new("squat_step_pose"), Hash40::new("squat_step_pose_back"));
    ret
}

// Piranha Plant's rise in the pot: standard lag
unsafe extern "C" fn packun_squat_tread_damage_rv_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = smashline::original_status(Main, fighter, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE_RV)(fighter);
    set_lag_rate(fighter, Hash40::new("squat_step_pose"), Hash40::new("squat_step_pose_back"));
    ret
}

// claude code: a footstooled foe who touches the ground starts the grounded reaction, not a knockdown. true = status changed
unsafe fn land(fighter: &mut L2CFighterCommon) -> bool {
    if fighter.global_table[globals::SITUATION_KIND] != SITUATION_KIND_GROUND {
        return false;
    }
    fighter.change_status(FIGHTER_STATUS_KIND_TREAD_DAMAGE.into(), false.into());
    true
}

// aerial reaction main loop, landing first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadDamageAir_Main)]
unsafe fn status_TreadDamageAir_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if land(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// aerial fall main loop, landing first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_TreadFall_Main)]
unsafe fn status_TreadFall_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if land(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// claude code: both aerial footstooled statuses drift like a normal fall (lua_bind_hook.rs, init_settings). the foe still
// stops dead first, as in vanilla
pub unsafe fn free_drift_kinetic(boma: &mut BattleObjectModuleAccessor, kinetic_type: i32) -> i32 {
    if !boma.is_fighter() {
        return kinetic_type;
    }
    if boma.is_status(*FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR) {
        KineticModule::clear_speed_all(boma);
        return *FIGHTER_KINETIC_TYPE_FALL;
    }
    if boma.is_status(*FIGHTER_STATUS_KIND_TREAD_FALL) {
        return *FIGHTER_KINETIC_TYPE_FALL;
    }
    kinetic_type
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_TreadDamage,
            status_TreadDamageRv,
            status_TreadDamageAir_Main,
            status_TreadFall_Main
        );
    }
}

// installs this file's hooks and Piranha Plant's statuses
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    smashline::Agent::new("packun")
        .status(Main, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE, packun_squat_tread_damage_main)
        .status(Main, *FIGHTER_PACKUN_STATUS_KIND_SQUAT_TREAD_DAMAGE_RV, packun_squat_tread_damage_rv_main)
        .install();
}
