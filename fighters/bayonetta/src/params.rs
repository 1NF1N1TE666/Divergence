// Bayonetta's Witch Time params, for her min_witch_time edit and the witch_time mode's min option
use super::*;
use crate::fighters::common::modes::witch_time::is_min_witch;

const PARAM_SPECIAL_LW: u64 = smash::hash40("param_special_lw");
const RECOVER: u64 = smash::hash40("recover_slow_frame");

// at min, her Witch Time's length never recovers from the floor opff.rs puts it at
pub unsafe fn witch_time_params(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == PARAM_SPECIAL_LW && param_hash == RECOVER && is_min_witch(owner) { Some(Param::Float(0.0)) } else { None }
}
