// Bayonetta's Witch Time params, for her max_witch_time and min_witch_time edits and the witch_time mode's options
use super::*;
use crate::fighters::common::modes::witch_time::witch_level;

const PARAM_SPECIAL_LW: u64 = smash::hash40("param_special_lw");
const USED_COST: u64 = smash::hash40("base_slow_frame_used_cost");
const SUCCESS_COST: u64 = smash::hash40("base_slow_frame_success_cost");
const RECOVER: u64 = smash::hash40("recover_slow_frame");

// at max, using Witch Time costs the next one nothing. at min its time never recovers from the floor opff.rs puts it at
pub unsafe fn witch_time_params(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type != PARAM_SPECIAL_LW {
        return None;
    }
    let level = match param_hash {
        USED_COST | SUCCESS_COST => config::Level::Max,
        RECOVER => config::Level::Min,
        _ => return None
    };
    if witch_level(owner) == Some(level) { Some(Param::Float(0.0)) } else { None }
}
