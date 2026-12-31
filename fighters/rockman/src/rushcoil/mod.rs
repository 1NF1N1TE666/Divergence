// Mega Man's Rush Coil article. Tornado Hold and Beat are Dionysus clones of it (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// Beat's one status, in place of every one the coil has before its exit: he holds Mega Man by the hands. the coil's
// spring is off for all of it, or it throws Mega Man as Rush does
unsafe extern "C" fn beat_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    AreaModule::enable_area(boma, *WEAPON_ROCKMAN_RUSHCOIL_AREA_KIND_SPRING, false, -1);
    KineticModule::unable_energy_all(boma);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_NONE));
    MotionModule::change_motion(boma, Hash40::new("wait"), 0.0, 1.0, false, 0.0, false, false);
    beat_loop(weapon);
    weapon.fastshift(L2CValue::Ptr(beat_loop as *const () as _))
}

// follows the hands while he is carried, then leaves
unsafe extern "C" fn beat_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let rockman = match config::fighter_of(boma) {
        Some(rockman) if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) > 0
            && [*FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_ROCKMAN_STATUS_KIND_SPECIAL_HI_JUMP].contains(&StatusModule::status_kind(rockman)) => rockman,
        _ => {
            weapon.change_status(WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_EXIT.into(), false.into());
            return 0.into();
        }
    };
    let mut left = Vector3f::zero();
    let mut right = Vector3f::zero();
    ModelModule::joint_global_position(rockman, Hash40::new("havel"), &mut left, false);
    ModelModule::joint_global_position(rockman, Hash40::new("haver"), &mut right, false);
    PostureModule::set_pos(boma, &Vector3f::new((left.x + right.x) / 2.0, (left.y + right.y) / 2.0, PostureModule::pos_z(rockman)));
    PostureModule::set_lr(boma, PostureModule::lr(rockman));
    0.into()
}

// nothing of the coil's own, which turns its spring back on
unsafe extern "C" fn beat_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

// makes the clones and installs their scripts and statuses
pub fn install() {
    article_clones::register(*FIGHTER_KIND_ROCKMAN, "rockman", *WEAPON_KIND_ROCKMAN_RUSHCOIL, Special::Up, &[(2, "tornadohold"), (3, "beat")]);

    let agent = &mut config::agent("rockman_tornadohold");
    acmd::install_tornado(agent);
    agent.install();

    let agent = &mut config::agent("rockman_beat");
    acmd::install_beat(agent);
    for status in [*WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_WAIT, *WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_FALL, *WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_LANDING, *WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_COIL_SQUAT, *WEAPON_ROCKMAN_RUSHCOIL_STATUS_KIND_COIL] {
        agent.status(Main, status, beat_main);
        agent.status(End, status, beat_end);
    }
    agent.install();
}
