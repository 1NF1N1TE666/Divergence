use super::*;
use globals::*;

const EFFECTIVE_FRAME: u64 = 0x202e02971b;

unsafe fn perma_deep_breathing(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_deep_breathing") {
        return;
    }
    let param_special_lw = hash40("param_special_lw");
    if boma.get_int(*FIGHTER_WIIFIT_INSTANCE_WORK_ID_INT_SPECIAL_LW_WAZA_EFFECTIVE_FRAME) <= 0 {
        boma.on_flag(*FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_RESERVE_SET_EFFECT);
    }
    for (field, rate) in [
        (0x1d3e7e27d6, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_ATTACK_RATE),
        (0x1d40887071, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_DAMAGE_RATE),
        (0x1bc7bda96d, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_WALK_RATE),
        (0x256d5d15ac, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_DAMAGE_REACTION_MUL),
        (0x20ec3fb7d9, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_DASH_SPEED_MUL),
        (0x1fa3e7a2c8, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_RUN_SPEED_MUL),
        (0x2206378e6d, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_GROUND_BRAKE_MUL),
        (0x213dc6f493, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_AIR_SPEED_X_MUL),
        (0x2100a6dd23, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_FLOAT_SPECIAL_LW_WAZA_EFFECTIVE_AIR_SPEED_Y_MUL),
    ] {
        let value = WorkModule::get_param_float(boma, param_special_lw, field);
        boma.set_float(value, rate);
    }
    let frame = WorkModule::get_param_int(boma, param_special_lw, EFFECTIVE_FRAME);
    boma.set_int(frame, *FIGHTER_WIIFIT_INSTANCE_WORK_ID_INT_SPECIAL_LW_WAZA_EFFECTIVE_FRAME);
}

unsafe extern "C" fn wiifit_frame(fighter: &mut L2CFighterCommon) {
    perma_deep_breathing(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, wiifit_frame);
}
