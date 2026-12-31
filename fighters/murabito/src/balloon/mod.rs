// Villager's balloon article: Extreme Balloon Trip's clone (article_clones.rs) and its bursts

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

unsafe extern "C" fn extreme_detach(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if StatusModule::status_kind(boma) != *WEAPON_MURABITO_BALLOON_STATUS_KIND_DETACH {
        return;
    }
    let life_out = (*boma).status_frame() > 0 && WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 2;
    let used_again = match config::fighter_of(boma) {
        Some(owner) => StatusModule::status_kind(owner) == *FIGHTER_STATUS_KIND_SPECIAL_HI,
        None => false
    };
    if life_out || used_again {
        WorkModule::on_flag(boma, *WEAPON_MURABITO_BALLOON_INSTANCE_WORK_ID_FLAG_BURST);
    }
}

pub unsafe fn lead_burst(boma: *mut BattleObjectModuleAccessor) -> bool {
    let owner = match config::fighter_of(boma) {
        Some(owner) => owner,
        None => return true
    };
    let own_id = (*boma).battle_object_id;
    let own_frame = (*boma).status_frame();
    for no in 0..2 {
        let article = ArticleModule::get_article_from_no(owner, *FIGHTER_MURABITO_GENERATE_ARTICLE_BALLOON, no);
        if article.is_null() {
            continue;
        }
        let id = lua_bind::Article::get_battle_object_id(article) as u32;
        if id == own_id || !sv_battle_object::is_active(id) {
            continue;
        }
        let other = sv_battle_object::module_accessor(id);
        if id < own_id
        && StatusModule::status_kind(other) == *WEAPON_MURABITO_BALLOON_STATUS_KIND_BURST
        && (*other).status_frame() == own_frame {
            return false;
        }
    }
    true
}

pub fn install() {
    article_clones::register(*FIGHTER_KIND_MURABITO, "murabito", *WEAPON_KIND_MURABITO_BALLOON, Special::Up, &[(2, "balloon_c2")]);

    let agent = &mut config::agent("murabito_balloon_c2");
    acmd::install_c2(agent);
    agent.on_line(Main, extreme_detach);
    agent.install();
}
