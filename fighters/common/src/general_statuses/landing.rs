// Landing: Second Jump Recovery on the common landing lag main loops (aerial landing lag included), LANDING's pass drop
use super::*;

// claude code: Brawl's transitional frame (Second Jump Recovery), stretched over LANDING and LANDING_LIGHT.
// LANDING_ATTACK_AIR gets its first 3 frames (Brawl's one frame, made easier), so the rest of its lag and
// autocancel windows still matter, and only if the aerial had no hitbox out as it landed. Every frame of it counts
// as airborne and grounded at once: a jump or special input puts the fighter in the air with an air
// action, once per airtime (SJR_USED, cleared by the first grounded status that is not one of these).
// The double jump is free: the jump count starts at 1 (FLY's motion needs it), the game's own air jump
// check picks JUMP_AERIAL or FLY (multijumpers), and sjr_flags gives the jump back (SJR_JUMP_REFUND). A special or aerial leaves with the count at 1, as after a ground jump.
// A jump wins over a special or aerial pressed on the same frame. An aerial out of it lands on the next
// frame as in Brawl: before the aerial turns its landing flag on, that is plain LANDING (SJR_USED stays on).
// A landing with a hitbox out has no transitional frame.
// Runs at the top of each main loop. true = status changed
unsafe fn landing_transition(fighter: &mut L2CFighterCommon) -> bool {
    let object = fighter.battle_object;
    if !fighter.is_situation(*SITUATION_KIND_GROUND)
    || VarModule::is_flag(object, vars::common::instance::SJR_USED)
    || landing_has_hitbox(fighter) {
        return false;
    }
    // aerial landing lag: its first 3 frames only (0-2), and only after an aerial that landed with no hitbox out
    if fighter.is_status(*FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR)
    && (fighter.boma().status_frame() > 2 || VarModule::is_flag(object, vars::common::instance::SJR_AERIAL_HIT)) {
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
        // count 1 as after a ground jump: multijumpers' FLY picks its numbered jump_aerial motion from the
        // count, and 0 gives one that doesn't exist (T-pose). sjr_flags hands the jump back once it is out
        fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        VarModule::on_flag(object, vars::common::instance::SJR_USED);
        VarModule::on_flag(object, vars::common::instance::SJR_JUMP_REFUND);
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
        return true;
    }
    // nothing came out: still on the ground
    landing_transition_situation(fighter, *SITUATION_KIND_GROUND);
    fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    false
}

// claude code: SJR_USED clears on the first grounded status outside SJR's own (ATTACK_AIR included: an SJR
// aerial is grounded for a frame before it lands). SJR_AERIAL_HIT follows ATTACK_AIR's hitboxes, so on
// LANDING_ATTACK_AIR's first frame it says whether the aerial landed with one out. runs every frame (opff,
// before the status main)
pub unsafe extern "C" fn sjr_flags(fighter: &mut L2CFighterCommon) {
    let object = fighter.battle_object;
    let boma = fighter.module_accessor;
    let next = StatusModule::status_kind_next(boma);
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && !fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ]) {
        VarModule::off_flag(object, vars::common::instance::SJR_USED);
    }
    // the SJR double jump is free: once JUMP_AERIAL or FLY is running, the jump it used comes back
    if VarModule::is_flag(object, vars::common::instance::SJR_JUMP_REFUND)
    && !StatusModule::is_changing(boma) {
        if fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_FLY])
        && fighter.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT) > 1 {
            fighter.dec_int(*FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        }
        VarModule::off_flag(object, vars::common::instance::SJR_JUMP_REFUND);
    }
    if fighter.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR)
    && !StatusModule::is_changing(boma) {
        if landing_has_hitbox(fighter) {
            VarModule::on_flag(object, vars::common::instance::SJR_AERIAL_HIT);
        } else {
            VarModule::off_flag(object, vars::common::instance::SJR_AERIAL_HIT);
        }
    }
    else if !fighter.is_status(*FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR)
    && next != *FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR {
        VarModule::off_flag(object, vars::common::instance::SJR_AERIAL_HIT);
    }
}

// true = the status has a hitbox out this frame (hitbox ids 0-7; past the array,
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

// claude code: LANDING drops through a soft platform on a down flick (exactly 3 frames: flick counter 0..2)
// started during the landing, so the flick of a platform cancel doesn't drop the fighter right back through
unsafe fn landing_pass(fighter: &mut L2CFighterCommon) -> bool {
    let flick = VarModule::get_int(fighter.object(), vars::common::instance::LEFT_STICK_FLICK_Y);
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && GroundModule::is_passable_ground(fighter.module_accessor)
    && flick < 3
    && flick <= fighter.boma().status_frame()
    && fighter.left_stick_y() < fighter.get_param_float("common", "pass_stick_y") {
        fighter.change_status(FIGHTER_STATUS_KIND_PASS.into(), true.into());
        return true;
    }
    false
}

// LANDING main loop body, transitional frame first, then the pass drop; a fighter back in the air falls instead. LANDING's
// registered main is a bind_address_call copy that calls this directly, never status_Landing_Main, so
// the check lives here. other statuses that borrow this body get no transitional frame
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_Landing_MainSub)]
unsafe fn status_Landing_MainSub(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_status(*FIGHTER_STATUS_KIND_LANDING)
    && (landing_transition(fighter) || landing_pass(fighter)) {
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

// LANDING_ATTACK_AIR main loop, transitional frame first (its first 3 frames only)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_LandingAttackAir_Main)]
unsafe fn status_LandingAttackAir_Main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if landing_transition(fighter) {
        return 0.into();
    }
    call_original!(fighter)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_Landing_MainSub,
            status_LandingLight_Main,
            status_LandingAttackAir_Main
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
