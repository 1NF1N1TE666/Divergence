// Captain Falcon's per-frame code.

use super::*;
use globals::*;
use config::Special;

// wizard's dropkick: the kick travels less once it has landed
unsafe extern "C" fn dropkick_landing(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_LW)
    || !boma.is_situation(*SITUATION_KIND_GROUND)
    || !boma.is_motion(Hash40::new("special_lw"))
    || boma.motion_frame() <= 13.0
    || config::custom_number(boma, Special::Down) != 3 {
        return;
    }
    let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
    lua_bind::FighterKineticEnergyMotion::set_speed_mul(energy, 1.34 / 2.51);
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, dropkick_landing);
}
