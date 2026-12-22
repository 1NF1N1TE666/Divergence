// Stunning Double Team's status: the counter without the teleport.
use super::*;
use globals::*;
use config::Special;

// claude code: Stunning Double Team (Sm4sh down custom 3). a caught hit goes to SPECIAL_LW_SPLIT, which here plays
// SPECIAL_LW_END's counterattack motion on the spot and ends in wait or fall. SPECIAL_LW_APPEAR never runs, so nothing
// hides or moves Lucario. the shocks are on that motion (acmd/specials.rs)
pub unsafe fn stunning_double_team(fighter: &mut L2CFighterCommon) {
    let split = *FIGHTER_LUCARIO_STATUS_KIND_SPECIAL_LW_SPLIT;
    let end_main = config::unswapped_status(fighter, *FIGHTER_LUCARIO_STATUS_KIND_SPECIAL_LW_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN);
    config::custom_status(fighter, Special::Down, split, *LUA_SCRIPT_STATUS_FUNC_INIT_STATUS, stunning_init as *const ());
    config::custom_status(fighter, Special::Down, split, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, end_main.get_ptr() as *const ());
}

// vanilla's suspends Lucario's effects for the split
unsafe extern "C" fn stunning_init(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}
