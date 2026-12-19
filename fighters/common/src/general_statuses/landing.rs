// landing: Second Jump Recovery out of LANDING and LANDING_LIGHT, halved LANDING_FALL_SPECIAL lag
use super::*;

// claude code: Second Jump Recovery. a jump input on any frame of LANDING or LANDING_LIGHT is a free double jump, and nothing
// else cancels that lag. the jump count starts at 1 (multijumpers' FLY picks its motion from it, 0 is a T-pose) and
// sjr_jump_refund gives the jump back. runs at the top of both main loops. true = status changed
unsafe fn second_jump_recovery(fighter: &mut L2CFighterCommon) -> bool {
    if !fighter.is_situation(*SITUATION_KIND_GROUND)
    || !fighter.boma().is_cat_flag(Cat1::JumpButton)
    || fighter.get_jump_count_max() < 2 {
        return false;
    }
    let boma = fighter.module_accessor;
    StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    fighter.global_table[globals::SITUATION_KIND] = (*SITUATION_KIND_AIR).into();
    fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    VarModule::on_flag(fighter.battle_object, vars::common::instance::SJR_JUMP_REFUND);
    // the game's air jump check sends multijumpers to FLY; JUMP_AERIAL if it says no
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL);
    for term in [
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL_BUTTON,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_FLY,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_FLY_BUTTON
    ] {
        WorkModule::enable_transition_term(boma, term);
    }
    if !fighter.sub_transition_group_check_air_jump_aerial().get_bool() {
        fighter.change_status(FIGHTER_STATUS_KIND_JUMP_AERIAL.into(), true.into());
    }
    true
}

// claude code: once the SJR double jump is running, the jump it used comes back. runs every frame (opff)
pub unsafe extern "C" fn sjr_jump_refund(fighter: &mut L2CFighterCommon) {
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::SJR_JUMP_REFUND)
    || StatusModule::is_changing(fighter.module_accessor) {
        return;
    }
    if fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_FLY])
    && fighter.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT) > 1 {
        fighter.dec_int(*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    }
    VarModule::off_flag(fighter.battle_object, vars::common::instance::SJR_JUMP_REFUND);
}

// LANDING main loop body, SJR first; a fighter back in the air falls instead. LANDING's registered main is a
// bind_address_call copy that calls this directly, never status_Landing_Main, so the check lives here. other statuses
// that borrow this body get no SJR
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_Landing_MainSub)]
unsafe fn status_Landing_MainSub(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_status(*FIGHTER_STATUS_KIND_LANDING)
    && second_jump_recovery(fighter) {
        return 1.into();
    }
    if fighter.global_table[globals::SITUATION_KIND] == SITUATION_KIND_AIR {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    call_original!(fighter)
}

// LANDING_LIGHT main loop, SJR first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_LandingLight_Main)]
unsafe fn status_LandingLight_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if second_jump_recovery(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// claude code: LANDING_FALL_SPECIAL's lag is halved. the special's own value is put back after, so it never halves twice;
// 0 means the motion at its own length, which plays twice as fast. after a footstool, the motion is stretched to fit
// footstool::LANDING_FRAME instead
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_landing_fall_special_init)]
unsafe fn sub_landing_fall_special_init(fighter: &mut L2CFighterCommon, motion: L2CValue) {
    let lag = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    fighter.set_float(lag * 0.5, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    call_original!(fighter, motion);
    fighter.set_float(lag, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    if VarModule::is_flag(fighter.battle_object, vars::common::instance::FOOTSTOOLED) {
        let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
        let mut cancel_frame = FighterMotionModuleImpl::get_cancel_frame(fighter.module_accessor, Hash40::new_raw(motion_kind), true);
        if cancel_frame <= 0.0 {
            cancel_frame = MotionModule::end_frame(fighter.module_accessor);
        }
        MotionModule::set_rate(fighter.module_accessor, cancel_frame / footstool::LANDING_FRAME);
    }
    else if lag == 0.0 {
        MotionModule::set_rate(fighter.module_accessor, 2.0);
    }
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_Landing_MainSub,
            status_LandingLight_Main,
            sub_landing_fall_special_init
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
