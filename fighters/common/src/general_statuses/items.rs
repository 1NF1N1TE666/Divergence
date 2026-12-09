// Item hooks: grounded Z-drop for every non-heavy item
use super::*;
use globals::*;

// claude code: the grab button on the ground drops any non-heavy held item straight down. Ultimate only lets a
// few items drop there (most fighter items throw instead). The drop happens before the item group's own checks,
// and the grab command is cleared so the same press can't grab next frame
#[skyline::hook(replace = L2CFighterCommon_sub_transition_group_check_ground_item)]
unsafe fn sub_transition_group_check_ground_item(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.boma();
    if fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_GROUND
    && boma.is_cat_flag(Cat1::Catch)
    && ItemModule::is_have_item(boma, 0)
    && ItemModule::get_have_item_size(boma, 0) != *ITEM_SIZE_HEAVY as u64 {
        ItemModule::drop_item(boma, 0.0, 0.0, 0);
        ControlModule::clear_command(boma, true);
        return true.into();
    }
    original!()(fighter)
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(sub_transition_group_check_ground_item);
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
}
