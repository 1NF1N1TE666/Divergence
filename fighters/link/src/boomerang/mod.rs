// Link's boomerang: installs its scripts, and Gale Boomerang's params.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;
use config::Param;

mod acmd;

const PARAM_SPECIAL_S: u64 = hash40("param_special_s");
const PARAM_BOOMERANG: u64 = hash40("param_boomerang");
const BOOMERANG_ANGLE_MAX: u64 = hash40("boomerang_angle_max");
const ACCEL: u64 = hash40("accel");

// claude code: Gale Boomerang is custom 1, which has no row of its own: it shares row 0 with the slots without customs.
// so its two values that differ from vanilla's are given here, only on slots with customs
unsafe fn gale_params(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    let value = match (param_type, param_hash) {
        (PARAM_SPECIAL_S, BOOMERANG_ANGLE_MAX) => Param::Float(24.1),
        (PARAM_BOOMERANG, ACCEL) => Param::Float(0.0442),
        _ => return None
    };
    if config::custom_number(owner, Special::Side) == 1 && config::has_customs(owner) {
        Some(value)
    } else {
        None
    }
}

// installs this file's scripts and params
pub fn install() {
    config::register_param_override(*FIGHTER_KIND_LINK, gale_params);
    article_clones::register(*FIGHTER_KIND_LINK, "link", *WEAPON_KIND_LINK_BOOMERANG, Special::Side, &[(1, "boomerang_c1"), (3, "boomerang_c3"), (4, "boomerang_c4"), (5, "boomerang_c5")]);

    let agent = &mut config::agent("link_boomerang_c1");
    acmd::install_c1(agent);
    agent.install();

    let agent = &mut config::agent("link_boomerang_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("link_boomerang_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("link_boomerang_c5");
    acmd::install_c5(agent);
    agent.install();
}
