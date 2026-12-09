// Villager's balloon article: the Extreme Balloon Trip bursts.

use super::*;

mod acmd;

// claude code: Extreme Balloon Trip (up B custom 2). After landing the balloons float off in DETACH. Ultimate removes
// them when their life ends; Sm4sh blows them up then, or when Villager uses up special again. FLAG_BURST makes
// DETACH's own main_loop switch to BURST (the c2 burst script holds the explosion box).
unsafe extern "C" fn extreme_detach(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    if config::custom_number(boma, Special::Up) != 2
    || StatusModule::status_kind(boma) != *WEAPON_MURABITO_BALLOON_STATUS_KIND_DETACH {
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

// claude code: Ultimate's 2 balloons are 2 articles, Sm4sh's popped one per press. When both burst on the same frame
// (attack-button cancel, life out, next up B) only the one with the lower object id spawns the explosion boxes, so a
// foe takes one 9%/6% explosion and not two.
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

// installs this file's hooks
pub fn install() {
    let agent = &mut config::agent("murabito_balloon");
    acmd::install(agent);
    agent.on_line(Main, extreme_detach);
    agent.install();
}
