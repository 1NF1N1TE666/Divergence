// Landing: the common landing lag main loops, with the transitional frame (Second Jump Recovery) first
use super::*;

// claude code: Brawl's transitional frame (Second Jump Recovery), stretched over all of common landing lag
// (LANDING, LANDING_LIGHT, LANDING_ATTACK_AIR; not special fall landing or fighters' own). Every frame of it
// counts as airborne and grounded at once: landing gave the jumps back, and a jump or special input puts
// the fighter back in the air with an air action. The double jump is free: JUMP_AERIAL adds 1 to the jump
// count, so it starts from 0 and the fighter leaves with every air jump, as after a ground jump. A special
// or aerial leaves with the count at 1, also as after a ground jump.
// A jump wins over a special or aerial pressed on the same frame: those can then come out of the double
// jump's first frame, as Brawl's SJR double jump allowed. An aerial lands at once (Brawl's landing-hitbox
// aerial), so it swaps this landing lag for that aerial's landing and its landing hitbox. A landing with
// a hitbox out has no transitional frame, so landing hitboxes can't cancel into each other forever.
// Runs at the top of each landing main loop: the loops send an airborne fighter to FALL, so the check
// returns before them once it changed status. true = status changed
unsafe fn landing_transition(fighter: &mut L2CFighterCommon) -> bool {
    if !fighter.is_situation(*SITUATION_KIND_GROUND)
    || landing_has_hitbox(fighter) {
        return false;
    }
    let jump = fighter.boma().is_cat_flag(Cat1::Jump | Cat1::JumpButton) && fighter.get_jump_count_max() >= 2;
    let special = fighter.boma().is_cat_flag(Cat1::SpecialAny);
    let aerial = fighter.boma().is_cat_flag(
        Cat1::AttackN | Cat1::AttackS3 | Cat1::AttackHi3 | Cat1::AttackLw3 | Cat1::AttackS4 | Cat1::AttackHi4 | Cat1::AttackLw4
        | Cat1::AttackAirN | Cat1::AttackAirF | Cat1::AttackAirB | Cat1::AttackAirHi | Cat1::AttackAirLw
    );
    if !jump && !special && !aerial {
        return false;
    }
    landing_transition_situation(fighter, *SITUATION_KIND_AIR);
    if jump {
        fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        fighter.change_status(FIGHTER_STATUS_KIND_JUMP_AERIAL.into(), true.into());
        return true;
    }
    fighter.set_int(1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    // the air special and aerial checks, with their terms switched on as in a fall. the hooks still
    // refuse locked specials
    let boma = fighter.module_accessor;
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
    if (special && fighter.sub_transition_group_check_air_special().get_bool())
    || (aerial && fighter.sub_transition_group_check_air_attack().get_bool()) {
        return true;
    }
    // nothing came out: still on the ground, in landing lag
    landing_transition_situation(fighter, *SITUATION_KIND_GROUND);
    fighter.set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    false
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

// LANDING_ATTACK_AIR main loop, transitional frame first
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
