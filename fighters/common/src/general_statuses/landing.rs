// Landing: Second Jump Recovery on the common landing lag and jump squat main loops, and its aerial landing lock
use super::*;

// claude code: Brawl's transitional frame (Second Jump Recovery), stretched over LANDING and LANDING_LIGHT
// (not LANDING_ATTACK_AIR, so aerials' autocancel windows matter) and JUMP_SQUAT. Every frame of it counts
// as airborne and grounded at once: a jump or special input puts the fighter in the air with an air
// action, once per airtime (SJR_USED, cleared by the first grounded status that is not one of these).
// The double jump is free: the jump count starts from 0 and the game's own air jump check picks
// JUMP_AERIAL or FLY (multijumpers). A special or aerial leaves with the count at 1, as after a ground jump.
// A jump wins over a special or aerial pressed on the same frame. An aerial out of it is held in the air
// until its cancel frame (attack_air_sjr_lock). A landing with a hitbox out has no transitional frame.
// JUMP_SQUAT clears the buffered jump press on its first frame, so its jump SJR needs a new press.
// Runs at the top of each main loop. true = status changed
unsafe fn landing_transition(fighter: &mut L2CFighterCommon) -> bool {
    let object = fighter.battle_object;
    // jump squat's first frame drops the buffered jump press that started it, so only a new press SJRs
    if fighter.is_status(*FIGHTER_STATUS_KIND_JUMP_SQUAT)
    && fighter.boma().status_frame() == 0 {
        ControlModule::clear_command_one(fighter.module_accessor, *FIGHTER_PAD_COMMAND_CATEGORY1, *FIGHTER_PAD_CMD_CAT1_JUMP_BUTTON);
    }
    if !fighter.is_situation(*SITUATION_KIND_GROUND)
    || VarModule::is_flag(object, vars::common::instance::SJR_USED)
    || landing_has_hitbox(fighter) {
        return false;
    }
    let jump = fighter.boma().is_cat_flag(Cat1::JumpButton) && fighter.get_jump_count_max() >= 2;
    let special = fighter.boma().is_cat_flag(Cat1::SpecialAny);
    let aerial = fighter.boma().is_cat_flag(
        Cat1::AttackN | Cat1::AttackS3 | Cat1::AttackHi3 | Cat1::AttackLw3 | Cat1::AttackS4 | Cat1::AttackHi4 | Cat1::AttackLw4
        | Cat1::AttackAirN | Cat1::AttackAirF | Cat1::AttackAirB | Cat1::AttackAirHi | Cat1::AttackAirLw
    );
    if !jump && !special && !aerial {
        return false;
    }
    landing_transition_situation(fighter, *SITUATION_KIND_AIR);
    let boma = fighter.module_accessor;
    if jump {
        fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        VarModule::on_flag(object, vars::common::instance::SJR_USED);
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
        return true;
    }
    fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    // the air special and aerial checks, with their terms switched on as in a fall. the hooks still
    // refuse locked specials
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL);
    WorkModule::enable_transition_term_group(boma, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ATTACK);
    for term in [
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW,
        *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_AIR
    ] {
        WorkModule::enable_transition_term(boma, term);
    }
    if special && fighter.sub_transition_group_check_air_special().get_bool() {
        VarModule::on_flag(object, vars::common::instance::SJR_USED);
        return true;
    }
    if aerial && fighter.sub_transition_group_check_air_attack().get_bool() {
        VarModule::on_flag(object, vars::common::instance::SJR_USED);
        VarModule::on_flag(object, vars::common::instance::SJR_AERIAL);
        return true;
    }
    // nothing came out: still on the ground
    landing_transition_situation(fighter, *SITUATION_KIND_GROUND);
    fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    false
}

// claude code: an aerial out of SJR stays airborne (stands on the floor in the air) until its cancel frame
unsafe fn attack_air_sjr_lock(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    if !VarModule::is_flag(object, vars::common::instance::SJR_AERIAL) {
        return;
    }
    if CancelModule::is_enable_cancel(fighter.module_accessor) {
        VarModule::off_flag(object, vars::common::instance::SJR_AERIAL);
        return;
    }
    if fighter.is_situation(*SITUATION_KIND_GROUND) {
        landing_transition_situation(fighter, *SITUATION_KIND_AIR);
    }
}

// claude code: SJR_USED clears on the first grounded status outside SJR's own; SJR_AERIAL clears once the
// aerial is gone. runs every frame (opff)
pub unsafe extern "C" fn sjr_flags(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let boma = fighter.module_accessor;
    let next = StatusModule::status_kind_next(boma);
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && !fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_JUMP_SQUAT,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ]) {
        VarModule::off_flag(object, vars::common::instance::SJR_USED);
    }
    if !fighter.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR)
    && next != *FIGHTER_STATUS_KIND_ATTACK_AIR {
        VarModule::off_flag(object, vars::common::instance::SJR_AERIAL);
    }
}

// true = the landing has a hitbox out this frame (hitbox ids 0-7; past the array,
// is_attack reads garbage and says yes)
unsafe fn landing_has_hitbox(fighter: &mut L2CFighterCommon) -> bool {
    (0..8).any(|id| AttackModule::is_attack(fighter.module_accessor, id, false))
}

// sets the situation, ground correction and the status script's copy of the situation together
unsafe fn landing_transition_situation(fighter: &mut L2CFighterCommon, situation: i32) {
    let correct = if situation == *SITUATION_KIND_AIR { *GROUND_CORRECT_KIND_AIR } else { *GROUND_CORRECT_KIND_GROUND };
    StatusModule::set_situation_kind(fighter.module_accessor, SituationKind(situation), true);
    GroundModule::correct(fighter.module_accessor, GroundCorrectKind(correct));
    fighter.global_table[globals::SITUATION_KIND] = situation.into();
}

// LANDING main loop body, transitional frame first; a fighter back in the air falls instead. LANDING's
// registered main is a bind_address_call copy that calls this directly, never status_Landing_Main, so
// the check lives here. other statuses that borrow this body get no transitional frame
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_Landing_MainSub)]
unsafe fn status_Landing_MainSub(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_status(*FIGHTER_STATUS_KIND_LANDING)
    && landing_transition(fighter) {
        return 1.into();
    }
    if fighter.global_table[globals::SITUATION_KIND] == SITUATION_KIND_AIR {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    call_original!(fighter)
}

// LANDING_LIGHT main loop, transitional frame first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_LandingLight_Main)]
unsafe fn status_LandingLight_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if landing_transition(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// JUMP_SQUAT main loop, transitional frame first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_JumpSquat_Main)]
unsafe fn status_JumpSquat_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if landing_transition(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// ATTACK_AIR main loop, SJR aerial landing lock first
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_AttackAir_Main_common)]
unsafe fn status_AttackAir_Main_common(fighter: &mut L2CFighterCommon) -> L2CValue {
    attack_air_sjr_lock(fighter);
    call_original!(fighter)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_Landing_MainSub,
            status_LandingLight_Main,
            status_JumpSquat_Main,
            status_AttackAir_Main_common
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
