// modes that act on a hit: crit, vampirism, witch time, turbo
use super::*;

// crit mode: any fighter's hit can crit like Hero's smash attacks (param_critical in his vl.prc,
// FighterSpecializer_Brave::lot_critical; studies/crit-mode.md). a hit counts if its hitbox traces back to a
// fighter (hit_owner)
pub unsafe fn is_crit_on() -> bool {
    config::modes().crit
}

// Hero's own roll as a smash attack comes out (FighterSpecializer_Brave::lot_critical): a permanent crit wins it
#[skyline::hook(offset = 0x855c70)]
unsafe extern "C" fn lot_critical_hook(hero: *mut smash::app::Fighter) {
    original!()(hero);
    let boma = (*(hero as *mut BattleObject)).module_accessor;
    if config::modes().crit_perma || ((*boma).kind() == *FIGHTER_KIND_BRAVE && config::has_edit(boma, "perma_crit")) {
        WorkModule::on_flag(boma, *FIGHTER_BRAVE_INSTANCE_WORK_ID_FLAG_CRITICAL_HIT);
    }
}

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
    if config::modes().crit_perma || smash::app::sv_math::rand(hash40("fighter"), VarModule::get_int(foe.object(), vars::common::tuning::CRIT_RATE)) == 0 { Some(owner_id) } else { None }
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
    // and a slam throw turns into a meteor (general_statuses/grab.rs)
    crate::fighters::common::general_statuses::grab::slam_meteor(foe, attacker_id, id, is_abs);
    // and a bury or stun in the air is noted (general_statuses/damage.rs)
    crate::fighters::common::general_statuses::damage::note_hold(foe, attacker_id, id, is_abs);
    // and the attacker can shield cancel it, the foe burst out of it (general_statuses/shield.rs)
    crate::fighters::common::general_statuses::shield::note_hit(foe, attacker_id, id, is_abs);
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
    *power = [kept[0] * VarModule::get_float((*foe).object(), vars::common::tuning::CRIT_POWER_MUL), kept[1] * VarModule::get_float((*foe).object(), vars::common::tuning::CRIT_POWER_MUL)];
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
    AttackModule::set_power_mul_4th(attacker, power * VarModule::get_float((*foe).object(), vars::common::tuning::CRIT_POWER_MUL));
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
    // his cut-in on a foe: the common params hold his numbers just for the call, since his own file isn't loaded without him
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let accessor = *((text + 0x52bc3b0) as *const usize);
    if accessor == 0 {
        return;
    }
    let common = *((accessor + 0x50) as *const usize);
    if common == 0 {
        return;
    }
    let bust = joint_pos(foe, Hash40::new("bust"), false);
    let pos = [bust.x, bust.y, 0.0, 0.0];
    let zoom = (common + 0xe30) as *mut CritZoom;
    let kept = *zoom;
    *zoom = CRIT_ZOOM;
    critical_cut_in(owner, foe.battle_object_id, &pos, -1, 0, 1, 0x10000, 0);
    *zoom = kept;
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

// claude code: vampirism mode. damage a hitbox deals to a fighter heals the fighter who owns it (articles, projectiles and
// items they threw resolve to them, hit_owner) by as much. a move's own lifesteal still heals on top. hits
// into a shield, on themselves and from hazards heal nothing
pub unsafe fn is_vampirism_on() -> bool {
    config::modes().vampirism
}

// a hit landed (collision_hit_hook): its owner heals its damage
pub unsafe fn vampirism_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    if !is_vampirism_on() {
        return;
    }
    let (Some(foe), Some(owner_id)) = (active_fighter(foe_id), hit_owner(attacker_id)) else { return };
    if damage <= 0.0 || owner_id == foe_id
    || is_shielding(foe) {
        return;
    }
    // a negative amount heals
    DamageModule::heal(sv_battle_object::module_accessor(owner_id), -damage, 0);
}

// Witch Time mode: every fighter's hits slow the foe, by Bayonetta's own Witch Time formula (her vl.prc
// param_special_lw, main 0x8248a0 / 0x825080; studies/witch-time-mode.md). a hit counts if its hitbox traces
// back to a fighter: their body, articles or items. `witch_time.min` keeps the penalty for using it at its highest,
// for Bayonetta's own too (fighters/bayonetta/src/params.rs)
pub unsafe fn is_witch_on() -> bool {
    config::modes().witch_time.is_some()
}

// true when this fighter's Witch Time is held at its shortest: by Bayonetta's edit, or the mode's option
pub unsafe fn is_min_witch(boma: *mut BattleObjectModuleAccessor) -> bool {
    config::has_edit(boma, "min_witch_time") || config::modes().witch_time == Some(config::Level::Min)
}

const WITCH_SCREEN_FADE: i32 = 4;

// her effects and sounds, merged into the common banks (studies/aura-effect, studies/monado-sounds)
const WITCH_START: &str = "sys_bayonetta_witchtime_start";
const WITCH_SLOW: &str = "sys_bayonetta_witchtime_slow";
const WITCH_CLOCK: &str = "sys_bayonetta_witchtime_clock";
const WITCH_END: &str = "sys_bayonetta_witchtime_end";
const WITCH_SCREEN: &str = "bayonetta_witchtime_screen2";
const WITCH_START_SOUND: &str = "se_common_witchtime_start";
const WITCH_LOOP_SOUND: &str = "se_common_witchtime_loop";
const WITCH_END_SOUND: &str = "se_common_witchtime_end";

// the fighters (by entry) slowed now, the screen effect stays while any is
static mut WITCH_SLOWED: [bool; 8] = [false; 8];
// the fighter holding the screen effect: only they can take it off
static mut WITCH_SCREEN_OWNER: Option<u32> = None;

// true if the hit is indirect: the byte vanilla reads off the hitbox (attack data +0x67), or with no hitbox
// left out, anything that isn't the fighter
unsafe fn witch_indirect(attacker: *mut BattleObjectModuleAccessor) -> bool {
    for id in 0..8 {
        if AttackModule::is_attack(attacker, id, false) {
            let data = AttackModule::attack_data(attacker, id, false) as *const u8;
            if !data.is_null() {
                return *data.add(0x67) == 0;
            }
        }
    }
    !(*attacker).is_fighter()
}

// Witch Time's checks and formula: the foe keeps the longest base slow and whose it is until they can be slowed
// (witch_fighter_frame)
pub unsafe fn witch_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    let (Some(foe), Some(owner_id)) = (active_fighter(foe_id), hit_owner(attacker_id)) else { return };
    if damage <= 0.0 || owner_id == foe_id {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    if !VarModule::has_var_module(owner.object()) || !VarModule::has_var_module(foe.object()) {
        return;
    }
    let mut base = if is_min_witch(owner) {
        VarModule::get_float(owner.object(), vars::common::tuning::WITCH_BASE_MIN)
    } else {
        VarModule::get_float(owner.object(), vars::common::tuning::WITCH_BASE_MAX) - VarModule::get_float(owner.object(), vars::common::instance::WITCH_PENALTY)
    };
    if witch_indirect(sv_battle_object::module_accessor(attacker_id)) {
        base -= VarModule::get_float(owner.object(), vars::common::tuning::WITCH_INDIRECT_COST);
    }
    base = base.clamp(VarModule::get_float(owner.object(), vars::common::tuning::WITCH_BASE_MIN), VarModule::get_float(owner.object(), vars::common::tuning::WITCH_BASE_MAX));
    if base > VarModule::get_float(foe.object(), vars::common::instance::WITCH_PENDING) {
        VarModule::set_float(foe.object(), vars::common::instance::WITCH_PENDING, base);
        VarModule::set_int(foe.object(), vars::common::instance::WITCH_ATTACKER, owner_id as i32);
    }
}

// a foe's percent for the formula. in stamina, the share of their HP that's gone
unsafe fn witch_percent(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let manager = function_hooks::fighter_manager();
    if smash::app::FighterUtil::is_hp_mode(boma) && !manager.is_null() && (0..8).contains(&entry) {
        let info = lua_bind::FighterManager::get_fighter_information(manager, smash::app::FighterEntryID(entry));
        if !info.is_null() {
            let max = lua_bind::FighterInformation::hit_point_max(info, false);
            if max > 0.0 {
                return (1.0 - lua_bind::FighterInformation::hit_point(info) / max).clamp(0.0, 1.0) * 100.0;
            }
        }
    }
    DamageModule::damage(boma, 0)
}

// one of her effects on a fighter
unsafe fn witch_effect(boma: &mut BattleObjectModuleAccessor, effect: &str, joint: &str, pos: &Vector3f) -> u32 {
    EffectModule::req_follow(boma, Hash40::new(effect), Hash40::new(joint), pos, &Vector3f::zero(), 1.0, true,
        *EFFECT_SUB_ATTRIBUTE_NO_SLOW as u32, 0, -1, 0, 0, false, false) as u32
}

// a clock effect, its one turn lasting the frames given
unsafe fn witch_clock(boma: &mut BattleObjectModuleAccessor, joint: &str, pos: &Vector3f, frames: i32) -> u32 {
    let handle = witch_effect(boma, WITCH_CLOCK, joint, pos);
    if handle != 0 {
        EffectModule::set_rate(boma, handle, VarModule::get_float(boma.object(), vars::common::tuning::WITCH_CLOCK_LENGTH) / frames as f32);
    }
    handle
}

// the attacker's effects off
unsafe fn witch_attacker_clear(boma: &mut BattleObjectModuleAccessor) {
    kill_kept(boma, vars::common::instance::WITCH_SELF_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_SELF_CLOCK);
    if VarModule::get_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME) > 0 {
        EffectModule::remove_common(boma, Hash40::new("color_normal"));
    }
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, 0);
}

// the foe's effects and loop sound off
unsafe fn witch_foe_clear(boma: &mut BattleObjectModuleAccessor) {
    kill_kept(boma, vars::common::instance::WITCH_FOE_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_FOE_CLOCK);
    if !VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::WITCH_SLOWED);
    SoundModule::stop_se_handle(boma, VarModule::get_int(boma.object(), vars::common::instance::WITCH_SOUND), 0);
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if (0..8).contains(&entry) {
        WITCH_SLOWED[entry as usize] = false;
    }
    if (0..8).all(|entry| !WITCH_SLOWED[entry]) {
        play_sound(boma, WITCH_END_SOUND);
    }
}

// true while a cut-in (a crit's zoom, or any other) is up, or its backdrop is still being cleared
unsafe fn is_cut_in_up() -> bool {
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    // FighterCutInManager's singleton
    let instance = *((text + 0x52b9850) as *const *const *const u8);
    if instance.is_null() || (*instance).is_null() {
        return false;
    }
    let manager = *instance;
    *manager.add(0xb9) != 0 || *manager.add(0x1e8) != 0
}

// the screen effect off, by the fighter holding it
unsafe fn witch_screen_clear() {
    if let Some(owner_id) = WITCH_SCREEN_OWNER {
        if sv_battle_object::is_active(owner_id) {
            EffectModule::remove_screen(sv_battle_object::module_accessor(owner_id), Hash40::new(WITCH_SCREEN), WITCH_SCREEN_FADE);
        }
    }
    WITCH_SCREEN_OWNER = None;
}

// every frame, every fighter (opff.rs): both sides of Witch Time. a KO ends it
pub unsafe extern "C" fn witch_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_witch_on() || !boma.is_fighter() {
        return;
    }
    // the screen effect is on while anyone's slowed, but waits out cut-ins. the game shows one screen
    // effect at a time, and a cut-in ending wipes the tint of whichever is up
    let is_wanted = (0..8).any(|entry| WITCH_SLOWED[entry]) && !is_cut_in_up();
    if is_wanted && WITCH_SCREEN_OWNER.is_none() {
        EffectModule::req_screen(boma, Hash40::new(WITCH_SCREEN), false, false, false);
        WITCH_SCREEN_OWNER = Some(boma.battle_object_id);
    } else if !is_wanted && WITCH_SCREEN_OWNER.is_some() {
        witch_screen_clear();
    }
    if is_out(boma) {
        VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
        if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
            SlowModule::clear(boma);
        }
        witch_foe_clear(boma);
        witch_attacker_clear(boma);
        return;
    }
    // the attacker's side each frame: the penalty wears off, the clock runs out
    let penalty = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENALTY) - VarModule::get_float(fighter.battle_object, vars::common::tuning::WITCH_RECOVER);
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENALTY, penalty.max(0.0));
    let left = VarModule::get_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME);
    if left > 1 {
        VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, left - 1);
    } else if left == 1 {
        witch_attacker_clear(boma);
        witch_effect(boma, WITCH_END, "top", &Vector3f { x: 0.0, y: 12.0, z: 0.0 });
    }
    // a caught hit slows the foe, once they're out of hitlag and not grabbed. a shielded hit doesn't. a longer
    // slow already running stays (SlowModule::set would cut it short)
    let base = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENDING);
    if base > 0.0 && !StopModule::is_stop(boma) && !LinkModule::is_link(boma, *LINK_NO_CAPTURE) {
        VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
        if !is_shielding(boma) {
            let attacker_id = VarModule::get_int(boma.object(), vars::common::instance::WITCH_ATTACKER) as u32;
            let frames = ((VarModule::get_float(fighter.battle_object, vars::common::tuning::WITCH_PERCENT_FRAME) * witch_percent(boma) + base.floor()) as i32).min(VarModule::get_int(fighter.battle_object, vars::common::tuning::WITCH_FRAME_MAX));
            let is_longer = frames > SlowModule::frame(boma, *FIGHTER_SLOW_KIND_NORMAL) as i32;
            if is_longer {
                SlowModule::set(boma, *FIGHTER_SLOW_KIND_NORMAL, VarModule::get_int(fighter.battle_object, vars::common::tuning::WITCH_SLOW_RATE), frames, false, attacker_id);
                // the foe's clock, purple glow and loop sound
                {
                    kill_kept(boma, vars::common::instance::WITCH_FOE_SLOW);
                    kill_kept(boma, vars::common::instance::WITCH_FOE_CLOCK);
                    let slow = witch_effect(boma, WITCH_SLOW, "bust", &Vector3f::zero());
                    let clock = witch_clock(boma, "bust", &Vector3f::zero(), frames);
                    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_SLOW, slow as i32);
                    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_CLOCK, clock as i32);
                    if !VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
                        VarModule::on_flag(boma.object(), vars::common::instance::WITCH_SLOWED);
                        let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
                        if (0..8).contains(&entry) {
                            WITCH_SLOWED[entry as usize] = true;
                        }
                        let sound = SoundModule::play_se(boma, Hash40::new(WITCH_LOOP_SOUND), true, false, false, false, enSEType(0));
                        VarModule::set_int(boma.object(), vars::common::instance::WITCH_SOUND, sound as i32);
                    }
                }
            }
            if sv_battle_object::is_active(attacker_id) {
                let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
                let penalty = VarModule::get_float(attacker.object(), vars::common::instance::WITCH_PENALTY) + VarModule::get_float(fighter.battle_object, vars::common::tuning::WITCH_COST);
                VarModule::set_float(attacker.object(), vars::common::instance::WITCH_PENALTY, penalty.min(VarModule::get_float(fighter.battle_object, vars::common::tuning::WITCH_BASE_MAX) - VarModule::get_float(fighter.battle_object, vars::common::tuning::WITCH_BASE_MIN)));
                if is_longer {
                    // the attacker's side of a slow starting: her flash, clock and sound
                    witch_attacker_clear(attacker);
                    let pos = Vector3f { x: 0.0, y: 12.0, z: 0.0 };
                    let slow = witch_effect(attacker, WITCH_SLOW, "top", &pos);
                    witch_effect(attacker, WITCH_START, "top", &pos);
                    let clock = witch_clock(attacker, "top", &pos, VarModule::get_int(fighter.battle_object, vars::common::tuning::WITCH_SELF_FRAME));
                    VarModule::set_int(attacker.object(), vars::common::instance::WITCH_SELF_SLOW, slow as i32);
                    VarModule::set_int(attacker.object(), vars::common::instance::WITCH_SELF_CLOCK, clock as i32);
                    VarModule::set_int(attacker.object(), vars::common::instance::WITCH_SELF_FRAME, VarModule::get_int(fighter.battle_object, vars::common::tuning::WITCH_SELF_FRAME));
                    if EffectModule::is_exist_common(attacker, Hash40::new("color_normal")) {
                        EffectModule::remove_common(attacker, Hash40::new("color_normal"));
                    }
                    EffectModule::req_common(attacker, Hash40::new("color_normal"), 0.0);
                    play_sound(attacker, WITCH_START_SOUND);
                }
            }
        }
    }
    if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED)
    && SlowModule::frame(boma, *FIGHTER_SLOW_KIND_NORMAL) as i32 <= 0 {
        witch_foe_clear(boma);
    }
}

// match start and training reset: nothing pending, no penalty
unsafe extern "C" fn witch_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_witch_on() || !boma.is_fighter() {
        return;
    }
    witch_foe_clear(boma);
    witch_attacker_clear(boma);
    WITCH_SLOWED = [false; 8];
    witch_screen_clear();
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENALTY, 0.0);
}

// every frame, every fighter (opff.rs): a landed hit opens every cancel
pub unsafe extern "C" fn turbo_fighter_frame(fighter: &mut L2CFighterCommon) {
    if !config::modes().turbo || !sv_information::is_ready_go() {
        return;
    }
    let boma = fighter.boma();
    if !boma.is_fighter() || !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) {
        return;
    }
    CancelModule::enable_cancel(boma);
    if boma.is_situation(*SITUATION_KIND_GROUND) {
        fighter.sub_wait_ground_check_common(false.into());
    } else {
        fighter.sub_air_check_fall_common();
    }
}

// installs this file's hooks
pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(crit_fighter_start)
        .install();
    skyline::install_hooks!(
        crit_damage_hook,
        crit_knockback_hook,
        lot_critical_hook
    );
    smashline::Agent::new("fighter")
        .on_start(witch_fighter_start)
        .install();
}
