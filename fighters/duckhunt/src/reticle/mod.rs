// Duck Hunt's NES Zapper shot: installs its scripts, and turns Zigzag Shot's the way its can faces.

use super::*;

mod acmd;

// turns the shot the way the can faces. a hit turns the can around, and the foe goes with it
pub unsafe fn face_can(boma: *mut BattleObjectModuleAccessor) {
    let Some(duck) = config::fighter_of(boma) else { return };
    if smash::app::utility::get_kind(&mut *duck) != *FIGHTER_KIND_DUCKHUNT
    || !ArticleModule::is_exist(duck, *FIGHTER_DUCKHUNT_GENERATE_ARTICLE_CAN) {
        return;
    }
    let can = ArticleModule::get_article(duck, *FIGHTER_DUCKHUNT_GENERATE_ARTICLE_CAN);
    let can = sv_battle_object::module_accessor(lua_bind::Article::get_battle_object_id(can) as u32);
    PostureModule::set_lr(boma, PostureModule::lr(can));
}

// one shot object fires at every kick of the can, but its script only runs for the first: between kicks it turns again
unsafe extern "C" fn zigzag_facing(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if config::custom_number(boma, config::Special::Neutral) == 3
    && WorkModule::get_int(boma, *WEAPON_DUCKHUNT_RETICLE_INSTANCE_WORK_ID_INT_USER_ID) == *WEAPON_DUCKHUNT_RETICLE_USER_ID_SPECIAL_N
    && WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 {
        face_can(boma);
    }
}

// installs this file's scripts
pub fn install() {
    let agent = &mut config::agent("duckhunt_reticle");
    acmd::install(agent);
    agent.on_line(Main, zigzag_facing);
    agent.install();
}
