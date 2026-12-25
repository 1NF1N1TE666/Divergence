// claude code: TEMPORARY. logs the Phantom's status, build step, HP and cancel flag to the Ryujinx log, to find why Phantom
// Breaker and Phantom Strike collapse as the charge ends. delete this file and its two lines in lib.rs once that is known
use super::*;

// status, build step and cancel flag of the last logged frame (one Zelda at a time is enough for the test)
static mut LAST: (i32, i32, bool) = (-1, -1, false);

// one line whenever any of the three changes, and every 5th frame of the attack
unsafe extern "C" fn phantom_log_frame(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let status = StatusModule::status_kind(boma);
    let step = WorkModule::get_int(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_INT_BUILD_STEP);
    let cancel = WorkModule::is_flag(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLAG_CANCEL);
    let frame = MotionModule::frame(boma);
    let attacking = status == *WEAPON_ZELDA_PHANTOM_STATUS_KIND_ATTACK && frame as i32 % 5 == 0;
    if LAST == (status, step, cancel) && !attacking {
        return;
    }
    LAST = (status, step, cancel);
    let owner = config::fighter_of(boma);
    crate::log(&format!(
        "[Divergence] phantom: custom {} status {} from {} step {} cancel {} hp {} level {} motion {:#x} frame {}/{} rate {} x {} solid {} fade {} alpha {} | zelda status {} damage {}",
        config::custom_number(boma, Special::Down),
        status,
        StatusModule::prev_status_kind(boma, 0),
        step,
        cancel,
        WorkModule::get_float(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLOAT_HP),
        WorkModule::get_float(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLOAT_CHARGE_LEVEL),
        MotionModule::motion_kind(boma),
        frame,
        MotionModule::end_frame(boma),
        MotionModule::rate(boma),
        PostureModule::pos_x(boma),
        WorkModule::is_flag(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLAG_SUBSTANTIATION),
        WorkModule::is_flag(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLAG_FADE),
        WorkModule::get_float(boma, *WEAPON_ZELDA_PHANTOM_INSTANCE_WORK_ID_FLOAT_ALPHA),
        owner.map_or(-1, |owner| StatusModule::status_kind(owner)),
        owner.map_or(-1.0, |owner| DamageModule::damage(owner, 0))
    ));
}

// installs the log on the Phantom
pub fn install() {
    let agent = &mut config::agent("zelda_phantom");
    agent.on_line(Main, phantom_log_frame);
    agent.install();
}
