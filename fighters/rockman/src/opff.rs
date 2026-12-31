// Mega Man's per-frame code.

use super::*;
use globals::*;
use config::Special;

// Skull Barrier: the skulls reflect for as long as they circle him, through every move he can do meanwhile
unsafe extern "C" fn skull_barrier_reflect(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let object = fighter.battle_object;
    if WorkModule::is_flag(boma, *FIGHTER_ROCKMAN_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_LEAFSHIELD)
    && config::custom_number(boma, Special::Down) == 2 {
        VarModule::on_flag(object, vars::rockman::instance::SKULL_REFLECTOR);
        shield!(fighter, *MA_MSC_CMD_REFLECTOR, *COLLISION_KIND_REFLECTOR, 0, Hash40::new("top"), 12, 0, 7, 0, 0, 7, 0, 1.2, 1.2, 25, false, 0.7, *FIGHTER_REFLECTOR_GROUP_HOMERUNBAT);
    } else if VarModule::is_flag(object, vars::rockman::instance::SKULL_REFLECTOR) {
        VarModule::off_flag(object, vars::rockman::instance::SKULL_REFLECTOR);
        shield!(fighter, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, 0, *FIGHTER_REFLECTOR_GROUP_HOMERUNBAT);
    }
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, skull_barrier_reflect);
}
