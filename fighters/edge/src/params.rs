// Sephiroth's One Winged param for his no_wing edit
use super::*;

const UPPER_LIMIT: u64 = smash::hash40("activate_point_upper_limit");

// the wing only comes out while the point it needs is under this limit. the point is a sum of percents, so it's always over
// this one
pub unsafe fn wing_params(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == PARAM_ONE_WINGED && param_hash == UPPER_LIMIT && config::has_lone_edit(owner, "no_wing", "perma_wing") {
        Some(Param::Float(-100000.0))
    } else {
        None
    }
}
