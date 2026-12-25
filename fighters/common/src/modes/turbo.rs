use super::*;

// every frame, every fighter (opff.rs): a landed hit opens every cancel
pub unsafe extern "C" fn turbo_fighter_frame(fighter: &mut L2CFighterCommon) {
    if !config::modes().turbo || !sv_information::is_ready_go() {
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
