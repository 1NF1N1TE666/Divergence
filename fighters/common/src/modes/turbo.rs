use super::*;

// turbo mode, borrowed from HDR's (utils/src/game_modes/turbo.rs, removed from HDR in 2024). while a fighter's attack has
// hit a hurtbox this status, it can cancel into anything: grounded actions on the ground, aerial ones in the air.
// shields don't count, and the same attack can follow itself
unsafe fn is_turbo_on() -> bool {
    config::modes().turbo
}

// every frame, every fighter (opff.rs): a landed hit opens every cancel
pub unsafe extern "C" fn turbo_fighter_frame(fighter: &mut L2CFighterCommon) {
    if !is_turbo_on() || !sv_information::is_ready_go() {
        return;
    }
    let boma = fighter.boma();
    if !boma.is_fighter() || !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        return;
    }
    CancelModule::enable_cancel(boma);
    if boma.is_situation(*SITUATION_KIND_GROUND) {
        fighter.sub_wait_ground_check_common(false.into());
    } else {
        fighter.sub_air_check_fall_common();
    }
}
