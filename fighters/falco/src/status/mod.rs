use super::*;
use globals::*;

// claude code: Twisting Bird plays special_hi4, the Fire Bird rush with a spin (motion_list.bin, d02specialhi4.nuanmb)
unsafe fn twisting_motion(boma: &mut BattleObjectModuleAccessor, motion: Hash40) -> Hash40 {
    if motion.hash == hash40("special_hi")
    && boma.is_fighter()
    && boma.kind() == *FIGHTER_KIND_FALCO
    && config::custom_number(boma, Special::Up) == 5 {
        return Hash40::new("special_hi4");
    }
    motion
}

// the rush's first motion
#[skyline::hook(replace = MotionModule::change_motion)]
unsafe fn falco_change_motion_divergence(boma: &mut BattleObjectModuleAccessor, motion: Hash40, start_frame: f32, rate: f32, arg5: bool, arg6: f32, arg7: bool, arg8: bool) -> u64 {
    let motion = twisting_motion(boma, motion);
    original!()(boma, motion, start_frame, rate, arg5, arg6, arg7, arg8)
}

// the rush going from ground to air or back
#[skyline::hook(replace = MotionModule::change_motion_inherit_frame)]
unsafe fn falco_inherit_motion_divergence(boma: &mut BattleObjectModuleAccessor, motion: Hash40, start_frame: f32, rate: f32, arg5: f32, arg6: bool, arg7: bool) -> u64 {
    let motion = twisting_motion(boma, motion);
    original!()(boma, motion, start_frame, rate, arg5, arg6, arg7)
}

pub fn install(agent: &mut Agent) {
    skyline::install_hooks!(falco_change_motion_divergence, falco_inherit_motion_divergence);
}
