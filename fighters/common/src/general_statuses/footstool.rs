// footstools: the foe falls helpless in the air and gets the special fall landing lag on the ground
use super::*;

// length of the special fall landing after a footstool, in frames (landing.rs)
pub const LANDING_FRAME: f32 = 60.0;

// claude code: a grounded foe goes straight to the special fall landing. the game picks TREAD_DAMAGE or TREAD_DAMAGE_AIR
// by itself (main 0x639c84), so swapping them as they start leaves the jumper's side alone
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_TreadDamage)]
unsafe fn status_pre_TreadDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    footstooled(fighter, *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL)
}

// claude code: an airborne foe stops dead, as in vanilla, then falls in special fall
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_TreadDamageAir)]
unsafe fn status_pre_TreadDamageAir(fighter: &mut L2CFighterCommon) -> L2CValue {
    KineticModule::clear_speed_all(fighter.module_accessor);
    footstooled(fighter, *FIGHTER_STATUS_KIND_FALL_SPECIAL)
}

// claude code: swaps the footstool reaction for `status_kind`. FOOTSTOOLED lets the fall past the universal no special
// fall (lua_bind_hook.rs) and gives the landing its own length (landing.rs). 0 lag = the last special's isn't reused
unsafe fn footstooled(fighter: &mut L2CFighterCommon, status_kind: i32) -> L2CValue {
    VarModule::on_flag(fighter.battle_object, vars::common::instance::FOOTSTOOLED);
    fighter.set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
    fighter.boma().set_status_kind_interrupt(status_kind);
    1.into()
}

// true while a fighter is stuck in a footstool's special fall
pub unsafe fn is_footstool_fall(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_status(*FIGHTER_STATUS_KIND_FALL_SPECIAL)
        && VarModule::is_flag(boma.object(), vars::common::instance::FOOTSTOOLED)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            status_pre_TreadDamage,
            status_pre_TreadDamageAir
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
