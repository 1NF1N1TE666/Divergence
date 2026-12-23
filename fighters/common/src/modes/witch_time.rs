use super::*;

// Witch Time mode: every fighter's hits slow the foe, by Bayonetta's own Witch Time formula (her vl.prc
// param_special_lw, main 0x8248a0 / 0x825080; studies/witch-time-mode.md). a hit counts if its hitbox traces
// back to a fighter: their body, articles or items. `witch_time.max` takes the penalty for using it away, from
// Bayonetta's own too (fighters/bayonetta/src/params.rs). `witch_time.min` keeps it at its highest
pub unsafe fn is_witch_on() -> bool {
    config::modes().witch_time.is_some()
}

// how strong this fighter's Witch Time is: Bayonetta's edits, then the mode's option. None with neither
pub unsafe fn witch_level(boma: *mut BattleObjectModuleAccessor) -> Option<config::Level> {
    if config::has_edit(boma, "max_witch_time") {
        Some(config::Level::Max)
    } else if config::has_edit(boma, "min_witch_time") {
        Some(config::Level::Min)
    } else {
        config::modes().witch_time
    }
}

// slow_rate, base_slow_frame_max, base_slow_frame_min, damage_slow_rate_frame, slow_frame_max, recover_slow_frame
const WITCH_SLOW_RATE: i32 = 8;
const WITCH_BASE_MAX: f32 = 90.0;
const WITCH_BASE_MIN: f32 = 22.0;
const WITCH_PERCENT_FRAME: f32 = 0.3;
const WITCH_FRAME_MAX: i32 = 240;
const WITCH_RECOVER: f32 = 0.04;
// base_slow_frame_used_cost + base_slow_frame_success_cost: a hit is a use and a success at once
const WITCH_COST: f32 = 60.0 + 40.0;
// 0x1f3421e7d7, taken off for an indirect hit
const WITCH_INDIRECT_COST: f32 = 30.0;
// self_clock_effect_frame, screen_effect_fade_frame, the clock effect's length
const WITCH_SELF_FRAME: i32 = 30;
const WITCH_SCREEN_FADE: i32 = 4;
const WITCH_CLOCK_LENGTH: f32 = 60.0;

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
// (witch_apply)
pub unsafe fn witch_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    let (Some(foe), Some(owner_id)) = (active_fighter(foe_id), hit_owner(attacker_id)) else { return };
    if damage <= 0.0 || owner_id == foe_id {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    if !VarModule::has_var_module(owner.object()) || !VarModule::has_var_module(foe.object()) {
        return;
    }
    let mut base = if witch_level(owner) == Some(config::Level::Min) {
        WITCH_BASE_MIN
    } else {
        WITCH_BASE_MAX - VarModule::get_float(owner.object(), vars::common::instance::WITCH_PENALTY)
    };
    if witch_indirect(sv_battle_object::module_accessor(attacker_id)) {
        base -= WITCH_INDIRECT_COST;
    }
    base = base.clamp(WITCH_BASE_MIN, WITCH_BASE_MAX);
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
        EffectModule::set_rate(boma, handle, WITCH_CLOCK_LENGTH / frames as f32);
    }
    handle
}

// the attacker's side of a slow starting: her flash, clock and sound
unsafe fn witch_attacker_start(boma: &mut BattleObjectModuleAccessor) {
    witch_attacker_clear(boma);
    let pos = Vector3f { x: 0.0, y: 12.0, z: 0.0 };
    let slow = witch_effect(boma, WITCH_SLOW, "top", &pos);
    witch_effect(boma, WITCH_START, "top", &pos);
    let clock = witch_clock(boma, "top", &pos, WITCH_SELF_FRAME);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_SLOW, slow as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_CLOCK, clock as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, WITCH_SELF_FRAME);
    if EffectModule::is_exist_common(boma, Hash40::new("color_normal")) {
        EffectModule::remove_common(boma, Hash40::new("color_normal"));
    }
    EffectModule::req_common(boma, Hash40::new("color_normal"), 0.0);
    play_sound(boma, WITCH_START_SOUND);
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

// the attacker's side each frame: the penalty wears off, the clock runs out
unsafe fn witch_attacker_tick(boma: &mut BattleObjectModuleAccessor) {
    let penalty = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENALTY) - WITCH_RECOVER;
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENALTY, penalty.max(0.0));
    let left = VarModule::get_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME);
    if left > 1 {
        VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, left - 1);
    } else if left == 1 {
        witch_attacker_clear(boma);
        witch_effect(boma, WITCH_END, "top", &Vector3f { x: 0.0, y: 12.0, z: 0.0 });
    }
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

// claude code: the screen effect is on while anyone's slowed, but waits out cut-ins. the game shows one screen
// effect at a time, and a cut-in ending wipes the tint of whichever is up
unsafe fn witch_screen_tick(boma: &mut BattleObjectModuleAccessor) {
    let is_wanted = (0..8).any(|entry| WITCH_SLOWED[entry]) && !is_cut_in_up();
    if is_wanted && WITCH_SCREEN_OWNER.is_none() {
        EffectModule::req_screen(boma, Hash40::new(WITCH_SCREEN), false, false, false);
        WITCH_SCREEN_OWNER = Some(boma.battle_object_id);
    } else if !is_wanted && WITCH_SCREEN_OWNER.is_some() {
        witch_screen_clear();
    }
}

// the foe's clock, purple glow and loop sound
unsafe fn witch_foe_start(boma: &mut BattleObjectModuleAccessor, frames: i32) {
    kill_kept(boma, vars::common::instance::WITCH_FOE_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_FOE_CLOCK);
    let slow = witch_effect(boma, WITCH_SLOW, "bust", &Vector3f::zero());
    let clock = witch_clock(boma, "bust", &Vector3f::zero(), frames);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_SLOW, slow as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_CLOCK, clock as i32);
    if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::WITCH_SLOWED);
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if (0..8).contains(&entry) {
        WITCH_SLOWED[entry as usize] = true;
    }
    let sound = SoundModule::play_se(boma, Hash40::new(WITCH_LOOP_SOUND), true, false, false, false, enSEType(0));
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SOUND, sound as i32);
}

// a caught hit slows the foe, once they're out of hitlag and not grabbed. a shielded hit doesn't. a longer
// slow already running stays (SlowModule::set would cut it short)
unsafe fn witch_apply(boma: &mut BattleObjectModuleAccessor) {
    let base = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENDING);
    if base <= 0.0 || StopModule::is_stop(boma) || LinkModule::is_link(boma, *LINK_NO_CAPTURE) {
        return;
    }
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
    if is_shielding(boma) {
        return;
    }
    let attacker_id = VarModule::get_int(boma.object(), vars::common::instance::WITCH_ATTACKER) as u32;
    let frames = ((WITCH_PERCENT_FRAME * witch_percent(boma) + base.floor()) as i32).min(WITCH_FRAME_MAX);
    let is_longer = frames > SlowModule::frame(boma, *FIGHTER_SLOW_KIND_NORMAL) as i32;
    if is_longer {
        SlowModule::set(boma, *FIGHTER_SLOW_KIND_NORMAL, WITCH_SLOW_RATE, frames, false, attacker_id);
        witch_foe_start(boma, frames);
    }
    if sv_battle_object::is_active(attacker_id) {
        let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
        if witch_level(attacker) != Some(config::Level::Max) {
            let penalty = VarModule::get_float(attacker.object(), vars::common::instance::WITCH_PENALTY) + WITCH_COST;
            VarModule::set_float(attacker.object(), vars::common::instance::WITCH_PENALTY, penalty.min(WITCH_BASE_MAX - WITCH_BASE_MIN));
        }
        if is_longer {
            witch_attacker_start(attacker);
        }
    }
}

// every frame, every fighter (opff.rs): both sides of Witch Time. a KO ends it
pub unsafe extern "C" fn witch_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_witch_on() || !boma.is_fighter() {
        return;
    }
    witch_screen_tick(boma);
    if is_out(boma) {
        VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
        if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
            SlowModule::clear(boma);
        }
        witch_foe_clear(boma);
        witch_attacker_clear(boma);
        return;
    }
    witch_attacker_tick(boma);
    witch_apply(boma);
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

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(witch_fighter_start)
        .install();
}
