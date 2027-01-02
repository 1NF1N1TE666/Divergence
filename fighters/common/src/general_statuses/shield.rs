// shield statuses: parry window, shield cancels and bursts, held shield SDI and shield breaks that last until respawn
use super::*;

// claude code: turns the shield into a parry for `shield_just_frame` frames. it reflects any projectile
// with no multipliers (1x damage, speed, lifetime, no hitlag) through the shield's own just-shield reflector
// group, like HDR's parry. the game only counts a shield hit as a parry while JUST_FRAME is above 0.
// `parry_window` below counts it down
pub unsafe fn open_parry_window(boma: &mut BattleObjectModuleAccessor) {
    let group = *FIGHTER_REFLECTOR_GROUP_JUST_SHIELD;
    let frames = boma.get_param_int("common", "shield_just_frame");
    boma.set_int(frames, *FIGHTER_STATUS_GUARD_ON_WORK_INT_JUST_FRAME);
    ShieldModule::set_shield_type(boma, ShieldType(*SHIELD_TYPE_JUST_SHIELD), *FIGHTER_SHIELD_KIND_GUARD, 0);
    ReflectorModule::set_status(boma, 0, ShieldStatus(*SHIELD_STATUS_NORMAL), group);
    ReflectorModule::set_attack_mul(boma, 1.0, group);
    ReflectorModule::set_speed_mul(boma, 1.0, group);
    ReflectorModule::set_life_mul(boma, 1.0, group);
    ReflectorModule::set_attack_limit(boma, 999.9, group);
    ReflectorModule::set_hit_stop_mul(boma, 0.0);
    VarModule::set_int(boma.object(), vars::common::instance::PARRY_WINDOW_FRAME, frames);
}

// claude code: stops reflecting; a shield that's still up goes back to a normal shield
pub unsafe fn close_parry_window(boma: &mut BattleObjectModuleAccessor) {
    ReflectorModule::set_status(boma, 0, ShieldStatus(*SHIELD_STATUS_NONE), *FIGHTER_REFLECTOR_GROUP_JUST_SHIELD);
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD]) {
        ShieldModule::set_shield_type(boma, ShieldType(*SHIELD_TYPE_GUARD), *FIGHTER_SHIELD_KIND_GUARD, 0);
        boma.set_int(0, *FIGHTER_STATUS_GUARD_ON_WORK_INT_JUST_FRAME);
    }
    VarModule::set_int(boma.object(), vars::common::instance::PARRY_WINDOW_FRAME, 0);
}

// claude code: counts down the parry window and closes it at 0, or
// right away once the fighter leaves the shield statuses (a landed parry, jumping out, etc.)
pub unsafe extern "C" fn parry_window(fighter: &mut L2CFighterCommon) {
    let frame = VarModule::get_int(fighter.battle_object, vars::common::instance::PARRY_WINDOW_FRAME);
    if frame <= 0 {
        return;
    }
    if frame <= 1 || !fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_GUARD_ON, 
        *FIGHTER_STATUS_KIND_GUARD, 
        *FIGHTER_STATUS_KIND_GUARD_OFF
    ]) {
        close_parry_window(fighter.boma());
    } else {
        VarModule::dec_int(fighter.battle_object, vars::common::instance::PARRY_WINDOW_FRAME);
    }
}

// claude code: a hit landed on `foe` (modes/on_hit.rs crit_damage_hook). the foe can burst out of it, whatever it came from
// but a windbox. the wait before a burst or the attacker's shield cancel starts over
pub unsafe fn note_hit(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) {
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object())
    || modes::is_shielding(&mut *foe) || !sv_battle_object::is_active(attacker_id) {
        return;
    }
    let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
    // power (+0x20), 0 on windboxes
    let data = AttackModule::attack_data(attacker, id, is_abs) as *const f32;
    if data.is_null() || *data.add(8) <= 0.0 {
        return;
    }
    VarModule::set_int((*foe).object(), vars::common::instance::SHIELD_BURST_FRAME, VarModule::get_int((*foe).object(), vars::common::tuning::BURST_START));
    if !is_abs && attacker.is_fighter() && VarModule::has_var_module(attacker.object()) {
        VarModule::set_int(attacker.object(), vars::common::instance::SHIELD_BURST_FRAME, VarModule::get_int(attacker.object(), vars::common::tuning::BURST_START));
    }
    // a press meant to cancel the foe's own hit isn't a burst
    if !damage::hit_statuses().contains(&StatusModule::status_kind(foe)) {
        VarModule::off_flag((*foe).object(), vars::common::instance::SHIELD_CANCEL_BUFFERED);
    }
}

// claude code: a shield cancel's GUARD_DAMAGE stays in the air if it starts there, and keeps nothing from the move before it
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_GuardDamage)]
unsafe fn status_pre_GuardDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::SHIELD_CANCEL) {
        return call_original!(fighter);
    }
    let (kinetic, correct) = if fighter.is_situation(*SITUATION_KIND_AIR) {
        (*FIGHTER_KINETIC_TYPE_FALL, *GROUND_CORRECT_KIND_AIR)
    } else {
        (*FIGHTER_KINETIC_TYPE_GROUND_STOP, *GROUND_CORRECT_KIND_GROUND)
    };
    StatusModule::init_settings(
        fighter.module_accessor,
        SituationKind(*SITUATION_KIND_NONE),
        kinetic,
        correct as u32,
        GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        false,
        *FIGHTER_TREADED_KIND_NO_REAC,
        false,
        false,
        false,
        0,
        0,
        0,
        0
    );
    0.into()
}

// claude code: marks a shield cancel as a parry, so vanilla's init, main and exit give it the parry's pose, effects and sound
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_ftStatusUniqProcessGuardDamage_initStatus)]
unsafe fn sub_ftStatusUniqProcessGuardDamage_initStatus(fighter: &mut L2CFighterCommon) -> L2CValue {
    if VarModule::is_flag(fighter.battle_object, vars::common::instance::SHIELD_CANCEL) {
        fighter.on_flag(*FIGHTER_STATUS_GUARD_ON_WORK_FLAG_JUST_SHIELD);
    }
    call_original!(fighter)
}

// claude code: a shield cancel gets its own main, since vanilla's sends a fighter in the air into tumble
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_GuardDamage)]
unsafe fn status_GuardDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::SHIELD_CANCEL) {
        return call_original!(fighter);
    }
    fighter.status_GuardDamage_common(true.into());
    fighter.sub_shift_status_main(L2CValue::Ptr(shield_cancel_main as *const () as _))
}

// shield cancel main: nothing to do, parry_reward ends it
unsafe extern "C" fn shield_cancel_main(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// claude code: powershield: a parry window at the start of shielding (Melee/Brawl/Smash 4)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_ftStatusUniqProcessGuardOn_initStatus)]
unsafe fn sub_ftStatusUniqProcessGuardOn_initStatus(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::PARRY_SHIELD_HELD) {
        open_parry_window(fighter.boma());
    }
    ret
}

// claude code: release parry (Ultimate): vanilla's window is forced to the same param, and it
// reflects at 1x
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_GuardOff_Common)]
unsafe fn status_GuardOff_Common(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    open_parry_window(fighter.boma());
    ret
}

// claude code: held shield SDI (general_statuses/mod.rs) in place of vanilla's flick version. sideways
// only, like vanilla's, at common `hit_stop_delay_guard_mul` times the hit's SDI multiplier. none on a parry
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_FighterStatusGuard__check_hit_stop_delay_flick)]
unsafe fn FighterStatusGuard__check_hit_stop_delay_flick(fighter: &mut L2CFighterCommon, user_mul: L2CValue) -> L2CValue {
    if !StopModule::is_hit(fighter.module_accessor)
    || fighter.is_flag(*FIGHTER_STATUS_GUARD_ON_WORK_FLAG_JUST_SHIELD)
    || fighter.is_flag(*FIGHTER_STATUS_GUARD_ON_WORK_FLAG_DISABLE_HIT_STOP_DELAY_STICK) {
        return false.into();
    }
    let mul = fighter.get_float(user_mul.get_i32()) * fighter.get_param_float("common", "hit_stop_delay_guard_mul");
    match general_statuses::held_sdi(fighter, mul) {
        Some((x, _)) => {
            apply_sdi(fighter, x, 0.0);
            true.into()
        }
        None => false.into()
    }
}

// claude code: shield breaks. there's no stun: the hit that broke the shield goes through it and hits
// the defender, the way a shield poke would, and the shield is gone until they respawn
// (is_shield_broken, requests.rs). a shield that runs out on its own (held too long) just breaks, with
// no hit. the break is caught as SHIELD_BREAK_FLY starts: the attacker's hitboxes are made over fresh,
// the way a multi-hit move clears and re-makes its hitboxes to hit again, so the same hitbox hits the
// now shieldless defender. SHIELD_BREAK_FLY's first frame hands control back, so FURAFURA never happens.
// (a set hit through ATTACK_ABS was tried first: it never lands on a fighter who isn't grabbed)

// claude code: the fighter (or projectile) whose hit just broke this shield. read before the new
// status clears its work values: the shield hit's attacker id (GUARD_DAMAGE's OBJECT_ID), if it holds
// one; otherwise the nearest fighter whose current move has hit a shield
unsafe fn shield_breaker(fighter: &mut L2CFighterCommon) -> Option<u32> {
    let own_id = (*fighter.battle_object).battle_object_id;
    let id = fighter.get_int(*FIGHTER_STATUS_GUARD_DAMAGE_WORK_INT_OBJECT_ID) as u32;
    if id != own_id && id != 0 && sv_battle_object::is_active(id) {
        return Some(id);
    }
    let manager = function_hooks::fighter_manager();
    if manager.is_null() {
        return None;
    }
    let own_x = PostureModule::pos_x(fighter.module_accessor);
    let own_y = PostureModule::pos_y(fighter.module_accessor);
    let mut nearest: Option<(u32, f32)> = None;
    for entry in 0..8 {
        let fighter_entry = lua_bind::FighterManager::get_fighter_entry(manager, FighterEntryID(entry));
        if fighter_entry == 0 {
            continue;
        }
        let id = lua_bind::FighterEntry::current_fighter_id(fighter_entry as *mut smash::app::FighterEntry) as u32;
        if id == own_id || !sv_battle_object::is_active(id) {
            continue;
        }
        let other = sv_battle_object::module_accessor(id);
        if !AttackModule::is_infliction_status(other, *COLLISION_KIND_MASK_SHIELD) {
            continue;
        }
        let dx = PostureModule::pos_x(other) - own_x;
        let dy = PostureModule::pos_y(other) - own_y;
        let distance = dx * dx + dy * dy;
        if nearest.map_or(true, |(_, best)| distance < best) {
            nearest = Some((id, distance));
        }
    }
    nearest.map(|(id, _)| id)
}

// claude code: SHIELD_BREAK_FLY is written over in place: a grounded standstill (no launch, no stun),
// whose first frame lands the stored hit or hands control back. a stun in the air uses it too, as a fall with no end but the
// ground (AIR_STUN, damage.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_ShieldBreakFly)]
unsafe fn status_pre_ShieldBreakFly(fighter: &mut L2CFighterCommon) -> L2CValue {
    if VarModule::is_flag(fighter.battle_object, vars::common::instance::AIR_STUN) {
        KineticModule::clear_speed_all(fighter.module_accessor);
        StatusModule::init_settings(
            fighter.module_accessor,
            SituationKind(*SITUATION_KIND_AIR),
            *FIGHTER_KINETIC_TYPE_FALL,
            *GROUND_CORRECT_KIND_AIR as u32,
            GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
            true,
            *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
            *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
            *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
            0
        );
        FighterStatusModuleImpl::set_fighter_status_data(
            fighter.module_accessor,
            false,
            *FIGHTER_TREADED_KIND_ENABLE,
            false,
            false,
            false,
            0,
            0,
            0,
            0
        );
        return 0.into();
    }
    VarModule::on_flag(fighter.battle_object, vars::common::instance::SHIELD_BROKEN);
    // makes every hitbox the attacker has out over fresh: the same data under the same id and
    // group, with an empty hit log, so it can hit everything again, the defender included. a hitbox's data is
    // copied out before AttackModule::clear, since the game's AttackData is bigger than the part skyline-smash
    // knows (0x100 bytes covers it)
    if let Some(attacker_id) = shield_breaker(fighter) {
        let attacker = sv_battle_object::module_accessor(attacker_id);
        for id in 0..8 {
            if !AttackModule::is_attack(attacker, id, false) {
                continue;
            }
            let data = AttackModule::attack_data(attacker, id, false) as *const u64;
            let mut copy = [0u64; 0x20];
            std::ptr::copy_nonoverlapping(data, copy.as_mut_ptr(), copy.len());
            let group = AttackModule::group(attacker, id) as i32;
            AttackModule::clear(attacker, id, false);
            AttackModule::set_attack(attacker, id, group, copy.as_ptr() as *const smash::app::AttackData);
        }
    }
    StatusModule::init_settings(
        fighter.module_accessor,
        SituationKind(*SITUATION_KIND_GROUND),
        *FIGHTER_KINETIC_TYPE_GROUND_STOP,
        *GROUND_CORRECT_KIND_GROUND as u32,
        GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        false,
        *FIGHTER_TREADED_KIND_ENABLE,
        false,
        false,
        false,
        0,
        0,
        0,
        0
    );
    0.into()
}

// claude code: vanilla's init launches the fighter upward; nothing happens here instead
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_ftStatusUniqProcessShieldBreakFly_initStatus)]
unsafe fn sub_ftStatusUniqProcessShieldBreakFly_initStatus(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// shield break launch: runs shield_break_main instead, or air_stun_main with vanilla's animation
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_ShieldBreakFly)]
unsafe fn status_ShieldBreakFly(fighter: &mut L2CFighterCommon) -> L2CValue {
    if VarModule::is_flag(fighter.battle_object, vars::common::instance::AIR_STUN) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::AIR_STUN);
        // vanilla's own start also makes them intangible and hands their shield back, so only its animation is used
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("shield_break_fly"), 0.0, 1.0, false, 0.0, false, false);
        return fighter.sub_shift_status_main(L2CValue::Ptr(air_stun_main as *const () as _));
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(shield_break_main as *const () as _))
}

// claude code: stunned in the air: falls until the ground, then the grounded stun (BIND), which needs a clatter timer to start
// with. damage_frame times it
unsafe extern "C" fn air_stun_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if fighter.is_situation(*SITUATION_KIND_GROUND) {
        let frames = VarModule::get_int(fighter.battle_object, vars::common::tuning::HOLD_FRAMES) as f32;
        ControlModule::start_clatter(boma, frames, 1.0, 0.0, *CONTROL_CLATTER_CAUSE_NONE as i8, 0, false, false);
        fighter.change_status(FIGHTER_STATUS_KIND_BIND.into(), false.into());
    } else if MotionModule::is_end(boma) {
        // vanilla's SHIELD_BREAK_FALL animation
        MotionModule::change_motion(boma, Hash40::new_raw(0xba547290c), 0.0, 1.0, false, 0.0, false, false);
    }
    0.into()
}

// shield break main: straight to WAIT or FALL, no stun
unsafe extern "C" fn shield_break_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let next = if fighter.is_situation(*SITUATION_KIND_GROUND) {
        *FIGHTER_STATUS_KIND_WAIT
    } else {
        *FIGHTER_STATUS_KIND_FALL
    };
    fighter.change_status(next.into(), false.into());
    0.into()
}

// claude code: no shield for the rest of the stock. the shield inputs are switched off (requests.rs)
pub unsafe fn is_shield_broken(boma: &mut BattleObjectModuleAccessor) -> bool {
    VarModule::is_flag(boma.object(), vars::common::instance::SHIELD_BROKEN)
}

// exo: SSB EXO's shield look (PhazoGanon, with permission; fighters/common/src/status/guard). the shield itself never
// shrinks, and a second, inner shield shows the health left
// claude code: the shield's size (what it's drawn at and what it blocks with) is always the full one. how much smaller
// vanilla's would be is kept for the inner shield
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_FighterStatusGuard__calc_shield_scale)]
unsafe fn FighterStatusGuard__calc_shield_scale(fighter: &mut L2CFighterCommon, shield: L2CValue) -> L2CValue {
    let shield_max = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD_MAX);
    let vanilla = call_original!(fighter, shield).get_f32();
    let full = call_original!(fighter, L2CValue::F32(shield_max)).get_f32();
    let ratio = if full > 0.0 { (vanilla / full).clamp(0.1, 1.0) } else { 1.0 };
    VarModule::set_float(fighter.battle_object, vars::common::instance::SHIELD_INNER_RATIO, ratio);
    L2CValue::F32(full)
}

// the shield's effects: smoke, a faint outer shield, and the inner one on top
#[skyline::hook(replace = smash::lua2cpp::L2CFighterAnimcmdEffectCommon_effect_GuardOnCommon)]
unsafe fn effect_GuardOnCommon(fighter: &mut smash::lua2cpp::L2CFighterAnimcmdEffectCommon) -> L2CValue {
    let agent = &mut fighter.agent;
    let lua_state = agent.lua_state_agent;
    let boma = agent.module_accessor;
    agent.clear_lua_stack();
    smash::app::sv_animcmd::is_excute(lua_state);
    if !agent.pop_lua_stack(1).get_bool() {
        return 0.into();
    }
    agent.clear_lua_stack();
    lua_args!(agent, Hash40::new("sys_shield_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    smash::app::sv_animcmd::EFFECT_FLW_POS(lua_state);
    agent.clear_lua_stack();
    lua_args!(agent, *FT_VAR_INT_TEAM_COLOR);
    let color = smash::app::sv_animcmd::get_value_int(lua_state, *FT_VAR_INT_TEAM_COLOR);
    for (scale, alpha) in [(1.0f32, 0.22f32), (inner_shield_ratio(boma), 0.6f32)] {
        agent.clear_lua_stack();
        lua_args!(agent, Hash40::new("sys_shield"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 0.1 * scale, false, 0, color);
        smash::app::sv_animcmd::EFFECT_FOLLOW_arg12(lua_state);
        agent.clear_lua_stack();
        lua_args!(agent, alpha);
        smash::app::sv_animcmd::LAST_EFFECT_SET_ALPHA(lua_state);
    }
    // the inner one came out last
    VarModule::set_int((*boma).object(), vars::common::instance::SHIELD_INNER_EFFECT, EffectModule::get_last_handle(boma) as i32);
    0.into()
}

// the inner shield's size next to the outer one (1.0 before the shield's first size is worked out)
unsafe fn inner_shield_ratio(boma: *mut BattleObjectModuleAccessor) -> f32 {
    let ratio = VarModule::get_float((*boma).object(), vars::common::instance::SHIELD_INNER_RATIO);
    if ratio > 0.0 { ratio } else { 1.0 }
}

// claude code: no shield drops: vanilla's platform drop check (a down input on a soft platform) says no in shield
#[skyline::hook(replace = L2CFighterCommon_sub_pass_chk)]
unsafe fn sub_pass_chk_hook(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_GUARD_ON,
        *FIGHTER_STATUS_KIND_GUARD,
        *FIGHTER_STATUS_KIND_GUARD_OFF,
        *FIGHTER_STATUS_KIND_GUARD_DAMAGE
    ]) {
        return false.into();
    }
    call_original!(fighter)
}

// every frame (opff.rs)
pub unsafe fn shield_frame(fighter: &mut L2CFighterCommon) {
    // claude code: the parry reward. the defender heals half their missing shield and can act after PARRY_HITLAG frames,
    // however long the hit's own hitlag is: it's cancelled and they're forced to WAIT, which allows every grounded option.
    // shield held through the parry gets no startup parry until it's released, or holding shield would chain
    // parries through every hit of a multi-hit move. a shield cancel ends the same way, in FALL if it's in the air. runs from
    // sys_line_system_control_fighter, which still runs during hitlag
    'parry_reward: {
        let boma = fighter.module_accessor;
        let object = fighter.battle_object;
        let is_shield_held = fighter.boma().is_button_on(Buttons::Guard | Buttons::GuardHold);
        if !is_shield_held {
            VarModule::off_flag(object, vars::common::instance::PARRY_SHIELD_HELD);
        }
        if !fighter.is_status(*FIGHTER_STATUS_KIND_GUARD_DAMAGE)
        || !fighter.is_flag(*FIGHTER_STATUS_GUARD_ON_WORK_FLAG_JUST_SHIELD) {
            VarModule::set_int(object, vars::common::instance::PARRY_FRAME, 0);
            VarModule::off_flag(object, vars::common::instance::SHIELD_CANCEL);
            break 'parry_reward;
        }
        let is_cancel = VarModule::is_flag(object, vars::common::instance::SHIELD_CANCEL);
        VarModule::inc_int(object, vars::common::instance::PARRY_FRAME);
        let frame = VarModule::get_int(object, vars::common::instance::PARRY_FRAME);
        if frame == 1 {
            // holds them still even if the hit has less hitlag, or none. one frame over, as it's cancelled below
            StopModule::set_other_stop(boma, VarModule::get_int(fighter.battle_object, vars::common::tuning::PARRY_HITLAG) + 1, StopOtherKind(*STOP_OTHER_KIND_NORMAL));
            if !is_cancel {
                let shield = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
                let shield_max = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD_MAX);
                fighter.set_float(shield + (shield_max - shield) * 0.5, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
            }
        }
        if frame < VarModule::get_int(fighter.battle_object, vars::common::tuning::PARRY_HITLAG) {
            break 'parry_reward;
        }
        if is_shield_held {
            VarModule::on_flag(object, vars::common::instance::PARRY_SHIELD_HELD);
        }
        close_parry_window(fighter.boma());
        ShieldModule::set_shield_type(boma, ShieldType(*SHIELD_TYPE_GUARD), *FIGHTER_SHIELD_KIND_GUARD, 0);
        fighter.set_int(0, *FIGHTER_STATUS_GUARD_ON_WORK_INT_JUST_FRAME);
        StopModule::cancel_hit_stop(boma);
        StopModule::cancel_other_stop(boma, StopOtherKind(*STOP_OTHER_KIND_NORMAL));
        let next = if is_cancel && fighter.is_situation(*SITUATION_KIND_AIR) {
            *FIGHTER_STATUS_KIND_FALL
        } else {
            *FIGHTER_STATUS_KIND_WAIT
        };
        StatusModule::change_status_force(boma, next, false);
    }
    // claude code: shield cancels and bursts. a shield press costs the whole shield until the next stock and puts the fighter into
    // a successful parry (GUARD_DAMAGE), on the ground or in the air. the attacker cancels their move with a press any time
    // after it has hit (is_infliction_status), the one who got hit bursts out with a press in the hitlag or anywhere in hitstun.
    // for both, an early press is kept until BURST_START, a later one comes at once. runs from sys_line_system_control_fighter, which still runs during hitlag
    'shield_cancel: {
        let boma = fighter.module_accessor;
        let object = fighter.battle_object;
        let burst_frame = VarModule::get_int(object, vars::common::instance::SHIELD_BURST_FRAME);
        let status_kind = StatusModule::status_kind(boma);
        let is_hurt = damage::hit_statuses().contains(&status_kind) || damage::is_bounce_status(status_kind);
        let is_hitstun = is_hurt && fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME) > 0.0;
        // throws don't count
        let is_hit = !is_hurt
        && !fighter.is_status(*FIGHTER_STATUS_KIND_THROW)
        && AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT);
        if !is_hit && burst_frame <= 0 && !is_hitstun {
            VarModule::off_flag(object, vars::common::instance::SHIELD_CANCEL_BUFFERED);
            break 'shield_cancel;
        }
        // held by someone: a throw's hit opens the burst as it lets go
        if LinkModule::is_link(boma, *LINK_NO_CAPTURE) {
            break 'shield_cancel;
        }
        if grab::held_opponent(boma).is_some()
        || fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL)
        || is_shield_broken(fighter.boma()) {
            VarModule::set_int(object, vars::common::instance::SHIELD_BURST_FRAME, 0);
            break 'shield_cancel;
        }
        if fighter.boma().is_button_trigger(Buttons::Guard) && !fighter.boma().is_button_on(Buttons::Catch) {
            VarModule::on_flag(object, vars::common::instance::SHIELD_CANCEL_BUFFERED);
        }
        // electric hits keep a hitlag of their own
        if general_statuses::is_hitlag(fighter.boma())
        || (is_hurt && (fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ELEC) || damage::is_bounce_freeze(fighter))) {
            break 'shield_cancel;
        }
        VarModule::set_int(object, vars::common::instance::SHIELD_BURST_FRAME, (burst_frame - 1).max(0));
        let is_open = burst_frame <= 1 && (is_hitstun || is_hit);
        if !is_open || !VarModule::is_flag(object, vars::common::instance::SHIELD_CANCEL_BUFFERED) {
            break 'shield_cancel;
        }
        VarModule::set_int(object, vars::common::instance::SHIELD_BURST_FRAME, 0);
        VarModule::off_flag(object, vars::common::instance::SHIELD_CANCEL_BUFFERED);
        VarModule::on_flag(object, vars::common::instance::SHIELD_BROKEN);
        // out of reach until the next stock, which starts with a full one
        let shield_max = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD_MAX);
        fighter.set_float(shield_max, *FIGHTER_INSTANCE_WORK_ID_FLOAT_GUARD_SHIELD);
        if is_hurt {
            // the launch ends with the hitstun
            KineticModule::clear_speed_all(boma);
            fighter.set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME);
        }
        VarModule::on_flag(object, vars::common::instance::SHIELD_CANCEL);
        StatusModule::change_status_force(boma, *FIGHTER_STATUS_KIND_GUARD_DAMAGE, false);
    }
    // claude code: a new stock gets its shield back. runs every frame from sys_line_system_control_fighter
    // (opff.rs); shield_reset covers a fighter starting over without dying (a training reset, say)
    if fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH,
        *FIGHTER_STATUS_KIND_ENTRY
    ]) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::SHIELD_BROKEN);
    }
    // the inner shield follows the health every frame, hitlag included (sys_line_system_control_fighter, opff.rs)
    'inner_shield: {
        let boma = fighter.module_accessor;
        let handle = VarModule::get_int(fighter.battle_object, vars::common::instance::SHIELD_INNER_EFFECT) as u32;
        if handle == 0 {
            break 'inner_shield;
        }
        if !EffectModule::is_exist_effect(boma, handle) {
            VarModule::set_int(fighter.battle_object, vars::common::instance::SHIELD_INNER_EFFECT, 0);
            break 'inner_shield;
        }
        let scale = 0.1 * inner_shield_ratio(boma);
        EffectModule::set_scale(boma, handle, &Vector3f::new(scale, scale, scale));
    }
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            sub_ftStatusUniqProcessGuardOn_initStatus,
            status_GuardOff_Common,
            status_pre_GuardDamage,
            sub_ftStatusUniqProcessGuardDamage_initStatus,
            status_GuardDamage,
            sub_pass_chk_hook,
            FighterStatusGuard__check_hit_stop_delay_flick,
            status_pre_ShieldBreakFly,
            sub_ftStatusUniqProcessShieldBreakFly_initStatus,
            status_ShieldBreakFly,
            FighterStatusGuard__calc_shield_scale,
            effect_GuardOnCommon
        );
    }
}

// claude code: a fighter starting (or restarting) gets its shield back
unsafe extern "C" fn shield_reset(fighter: &mut L2CFighterCommon) {
    VarModule::off_flag(fighter.battle_object, vars::common::instance::SHIELD_BROKEN);
}

// installs this file's hooks
pub fn install() {
    // claude code: a shield at exactly 0 breaks too. vanilla only breaks one below 0 (b.pl -> b.gt), and whole
    // damage on a whole `shield_max` lands on 0
    unsafe { let _ = skyline::patching::Patch::in_text(0x64160c).data(0x54000A4Cu32); }
    skyline::nro::add_hook(nro_hook);
    smashline::Agent::new("fighter")
        .on_init(shield_reset)
        .on_start(shield_reset)
        .install();
}
