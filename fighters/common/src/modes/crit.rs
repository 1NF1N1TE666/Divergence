use super::*;

// crit mode: any fighter's hit can crit like Hero's smash attacks (param_critical in his vl.prc,
// FighterSpecializer_Brave::lot_critical; studies/crit-mode.md). a hit counts if its hitbox traces back to a
// fighter (hit_owner)
pub unsafe fn is_crit_on() -> bool {
    config::modes().crit
}

// true when this fighter's hits that can crit always do: by crit.perma, or for Hero by his perma_crit edit, which only his
// smash attacks ask about (lot_critical_hook)
pub unsafe fn is_perma_crit(boma: *mut BattleObjectModuleAccessor) -> bool {
    config::modes().crit_perma || ((*boma).kind() == *FIGHTER_KIND_BRAVE && config::has_edit(boma, "perma_crit"))
}

// Hero's own roll as a smash attack comes out (FighterSpecializer_Brave::lot_critical): a permanent crit wins it
#[skyline::hook(offset = 0x855c70)]
unsafe extern "C" fn lot_critical_hook(hero: *mut smash::app::Fighter) {
    original!()(hero);
    let boma = (*(hero as *mut BattleObject)).module_accessor;
    if is_perma_crit(boma) {
        WorkModule::on_flag(boma, *FIGHTER_BRAVE_INSTANCE_WORK_ID_FLAG_CRITICAL_HIT);
    }
}

// one hit in 8 (rate), at twice the damage
const CRIT_RATE: i32 = 8;
const CRIT_POWER_MUL: f32 = 2.0;
// his crit sound, merged into se_common (studies/monado-sounds)
const CRIT_SOUND: &str = "se_common_crit_hit";
// the zoom's numbers, laid out like the common ones at FighterParamAccessor2's common params + 0xe30
#[repr(C)]
#[derive(Clone, Copy)]
struct CritZoom {
    frame: i32,
    slow_rate: i32,
    zoom_rate: f32,
    zoom_in_frame: i32,
    offset_x: f32,
    offset_y: f32,
    one_on_one: i32,
    bg_only_frame: i32,
}

// his param_critical. one_on_one: zooms only with two fighters left
const CRIT_ZOOM: CritZoom = CritZoom {
    frame: 40, slow_rate: 4, zoom_rate: 4.8, zoom_in_frame: 3, offset_x: 0.0, offset_y: 0.5, one_on_one: 1, bg_only_frame: 30
};

// starts a critical hit cut-in (zoom, slowdown, lightning backdrop). with kind -1 it reads the common params
#[skyline::from_offset(0x695f20)]
unsafe extern "C" fn critical_cut_in(owner: *mut BattleObjectModuleAccessor, foe_id: u32, pos: *const [f32; 4], kind: i32, param: u64, flags: u64, arg6: u64, arg7: u32) -> u64;

// his cut-in on a foe: the common params hold his numbers just for the call, since his own file isn't loaded without him
unsafe fn crit_cut_in(owner: &mut BattleObjectModuleAccessor, foe: &mut BattleObjectModuleAccessor) {
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let accessor = *((text + 0x52bc3b0) as *const usize);
    if accessor == 0 {
        return;
    }
    let common = *((accessor + 0x50) as *const usize);
    if common == 0 {
        return;
    }
    let mut bust = Vector3f::zero();
    ModelModule::joint_global_position(foe, Hash40::new("bust"), &mut bust, false);
    let pos = [bust.x, bust.y, 0.0, 0.0];
    let zoom = (common + 0xe30) as *mut CritZoom;
    let kept = *zoom;
    *zoom = CRIT_ZOOM;
    critical_cut_in(owner, foe.battle_object_id, &pos, -1, 0, 1, 0x10000, 0);
    *zoom = kept;
}

// the fighter whose hit on this foe crits, if it does. every hit rolls (none with crit.perma), each one of a multihit too.
// Hero's smash attacks roll on their own
unsafe fn crit_hit(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) -> Option<u32> {
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object()) {
        return None;
    }
    let foe = &mut *foe;
    let owner_id = hit_owner(attacker_id)?;
    if owner_id == foe.battle_object_id {
        return None;
    }
    let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
    if attacker.is_fighter() && attacker.kind() == *FIGHTER_KIND_BRAVE
    && attacker.is_status_one_of(&[*FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_LW4]) {
        return None;
    }
    // power (+0x20), 0 on windboxes
    let data = AttackModule::attack_data(attacker, id, is_abs) as *const f32;
    if data.is_null() || *data.add(8) <= 0.0 {
        return None;
    }
    if config::modes().crit_perma || smash::app::sv_math::rand(hash40("fighter"), CRIT_RATE) == 0 { Some(owner_id) } else { None }
}

// a hit as DamageModule's two listeners get it: who hit, with which hitbox, absolute (throws) or not
unsafe fn crit_log(log: *const u8) -> (u32, i32, bool) {
    (*(log.add(0x24) as *const u32), *log.add(0x32) as i32, *log.add(0x35) != 0)
}

// the hit's damage (DamageModule's listener for event 8). on a crit, the power it's worked out from is doubled
#[skyline::hook(offset = 0x4026c0)]
unsafe extern "C" fn crit_damage_hook(damage_module: *const u64, event: *mut u8) {
    let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
    let log = *(event.add(0x28) as *const *const u8);
    // skipped by the original
    if log.is_null() || *log.add(0x37) != 0 {
        return original!()(damage_module, event);
    }
    let (attacker_id, id, is_abs) = crit_log(log);
    // claude code: every hit (crit mode or not) marks the foe inescapable or not (general_statuses/damage.rs)
    crate::fighters::common::general_statuses::damage::note_inescapable(foe, attacker_id, id, is_abs);
    if !is_crit_on() {
        return original!()(damage_module, event);
    }
    let owner = crit_hit(foe, attacker_id, id, is_abs);
    // the knockback that follows goes by this
    if !foe.is_null() && (*foe).is_fighter() && VarModule::has_var_module((*foe).object()) {
        VarModule::set_flag((*foe).object(), vars::common::instance::CRIT_ROLLED, owner.is_some());
        VarModule::set_int((*foe).object(), vars::common::instance::CRIT_ATTACKER, attacker_id as i32);
    }
    let Some(owner_id) = owner else {
        return original!()(damage_module, event);
    };
    // the power for the damage, and for the percent the knockback reads
    let power = event.add(0x10) as *mut [f32; 2];
    let kept = *power;
    *power = [kept[0] * CRIT_POWER_MUL, kept[1] * CRIT_POWER_MUL];
    original!()(damage_module, event);
    *power = kept;
    VarModule::on_flag((*foe).object(), vars::common::instance::CRIT_PENDING);
    VarModule::set_int((*foe).object(), vars::common::instance::CRIT_OWNER, owner_id as i32);
}

// the same hit's knockback (event 9, right after), from the attacker's power. doubled for the call if the damage crit
#[skyline::hook(offset = 0x402cc0)]
unsafe extern "C" fn crit_knockback_hook(damage_module: *const u64, event: *mut u8) {
    if !is_crit_on() {
        return original!()(damage_module, event);
    }
    let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
    let (attacker_id, _, _) = crit_log(*(event.add(0x18) as *const *const u8));
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object())
    || !VarModule::is_flag((*foe).object(), vars::common::instance::CRIT_ROLLED)
    || VarModule::get_int((*foe).object(), vars::common::instance::CRIT_ATTACKER) as u32 != attacker_id
    || !sv_battle_object::is_active(attacker_id) {
        return original!()(damage_module, event);
    }
    let attacker = sv_battle_object::module_accessor(attacker_id);
    let power = AttackModule::power_mul_4th(attacker);
    AttackModule::set_power_mul_4th(attacker, power * CRIT_POWER_MUL);
    original!()(damage_module, event);
    AttackModule::set_power_mul_4th(attacker, power);
}

// a crit that hit plays his zoom and sound. one into a shield doesn't
pub unsafe fn crit_show(foe: &mut BattleObjectModuleAccessor) {
    if !VarModule::is_flag(foe.object(), vars::common::instance::CRIT_PENDING) {
        return;
    }
    VarModule::off_flag(foe.object(), vars::common::instance::CRIT_PENDING);
    let owner_id = VarModule::get_int(foe.object(), vars::common::instance::CRIT_OWNER) as u32;
    if !sv_battle_object::is_active(owner_id)
    || is_shielding(foe) {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    play_sound(owner, CRIT_SOUND);
    crit_cut_in(owner, foe);
}

// every frame, every fighter (opff.rs): a crit the collision hook missed shows
pub unsafe extern "C" fn crit_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_crit_on() || !boma.is_fighter() {
        return;
    }
    crit_show(boma);
}

// match start and training reset: nothing pending
unsafe extern "C" fn crit_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_crit_on() || !boma.is_fighter() {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::CRIT_PENDING);
    VarModule::off_flag(boma.object(), vars::common::instance::CRIT_ROLLED);
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(crit_fighter_start)
        .install();
    skyline::install_hooks!(
        crit_damage_hook,
        crit_knockback_hook,
        lot_critical_hook
    );
}
