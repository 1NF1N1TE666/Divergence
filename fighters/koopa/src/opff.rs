use super::*;
use globals::*;
use config::Special;

static mut DASH_SLASH_AIR: [bool; 8] = [false; 8];

unsafe extern "C" fn dash_slash_landing(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8;
    if config::custom_number(boma, Special::Side) != 3
    || StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_S {
        DASH_SLASH_AIR[entry] = false;
        return;
    }
    let grounded = StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
        || GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_DOWN as u32);
    if !grounded {
        DASH_SLASH_AIR[entry] = true;
        return;
    }
    if DASH_SLASH_AIR[entry] {
        DASH_SLASH_AIR[entry] = false;
        AttackModule::clear_all(boma);
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_GROUND), true);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING_LIGHT.into(), false.into());
    }
}

unsafe extern "C" fn flying_fortress_ground(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Up) != 2 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_A {
        if (*boma).status_frame() <= 1
        && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_G
        && KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) < 1.0
        && MotionModule::frame(boma) < 10.0 {
            GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 3.9);
        }
        return;
    }
    if MotionModule::motion_kind(boma) != hash40("special_hi")
    || StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND
    || MotionModule::frame(boma) < 5.0 {
        return;
    }
    PostureModule::add_pos(boma, &Vector3f { x: 0.0, y: 1.0, z: 0.0 });
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
    fighter.change_status(FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_A.into(), false.into());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, dash_slash_landing);
    agent.on_line(Main, flying_fortress_ground);
}
