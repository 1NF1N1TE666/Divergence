// hitbox hooks: every ATTACK and ATTACK_ABS call passes through here, so Divergence's
// aura mode, reverse-hit rules and inescapable-hit marks apply to every fighter and article
use super::*;

// ATTACK: scales damage by Aura, sizes projectiles for aura mode, and turns
// F/B/POS facing checks into POS so reverse hits follow position (fighters, Luma, Pikmin)
#[skyline::hook(replace = smash::app::sv_animcmd::ATTACK)]
unsafe fn attack_replace(lua_state: u64) {
    let mut l2c_agent = L2CAgent::new(lua_state);
    let mut hitbox_params: Vec<L2CValue> = (0..36).map(|i| l2c_agent.pop_lua_stack(i + 1)).collect();
    l2c_agent.clear_lua_stack();
    // claude code: divergent variants rewrite their own hitboxes (divergent_variants.rs)
    crate::fighters::common::divergent_variants::rewrite_attack(sv_system::battle_object_module_accessor(lua_state), &mut hitbox_params);
    // claude code: autolink angles (362+) and set knockback (FKB > 0) are inescapable hits: no reverse
    // hit, and the foe gets no SDI, ASDI, DI or drift DI out of them (general_statuses/damage.rs)
    let is_inescapable = hitbox_params[4].get_i32() >= 362 || hitbox_params[6].get_i32() > 0;
    // reverse hits only on hitboxes that already check by position or facing (F, B, POS);
    // SPEED and other kinds keep their own direction, and so do most articles (reverse_hit_object)
    let lr_check = hitbox_params[18].get_i32();
    let boma = &mut *sv_system::battle_object_module_accessor(lua_state);
    crate::fighters::common::general_statuses::damage::mark_inescapable(boma, hitbox_params[0].get_i32(), is_inescapable);
    let can_reverse = (lr_check == *ATTACK_LR_CHECK_F || lr_check == *ATTACK_LR_CHECK_B || lr_check == *ATTACK_LR_CHECK_POS)
        && reverse_hit_object(boma);
    // claude code: aura mode, damage times Aura, and a projectile's size takes it (modes)
    let aura = modes::aura::power_mul(boma);
    modes::aura::scale_projectile(boma);
    // claude code: and one on a weapon takes the weapon's size
    modes::aura::weapon_hitbox(boma, &mut hitbox_params);
    let damage = hitbox_params[3].get_f32();
    hitbox_params[3] = L2CValue::new_num(damage * aura);
    if is_inescapable {
        // claude code: an inescapable hit ignores the foe's weight (and gravity: general_statuses/damage.rs)
        hitbox_params[19] = L2CValue::Bool(true);
    } else if can_reverse {
        hitbox_params[18] = L2CValue::new_int(*ATTACK_LR_CHECK_POS as u64);
    }
    for param in hitbox_params.iter_mut() {
        l2c_agent.push_lua_stack(param);
    }
    original!()(lua_state);
}

// claude code: who gets reverse hits: fighters, plus Luma and Pikmin while they fight on their own. No other
// article or item (a projectile's facing can send a foe the wrong way). Luma Shot / Star Bits and Pikmin Throw keep theirs
unsafe fn reverse_hit_object(boma: &mut BattleObjectModuleAccessor) -> bool {
    if boma.is_fighter() {
        return true;
    }
    if !boma.is_weapon() {
        return false;
    }
    let status = StatusModule::status_kind(boma);
    match boma.kind() {
        kind if kind == *WEAPON_KIND_ROSETTA_TICO => ![
            *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_START,
            *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_CHARGE,
            *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_SHOOT,
            *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_N_END,
            *WEAPON_ROSETTA_TICO_STATUS_KIND_SPECIAL_S
        ].contains(&status),
        kind if kind == *WEAPON_KIND_PIKMIN_PIKMIN => ![
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S_START,
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S,
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S_CLING,
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S_CLING_REMOVE,
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S_CLING_SLEEP,
            *WEAPON_PIKMIN_PIKMIN_STATUS_KIND_SPECIAL_S_LANDING
        ].contains(&status),
        _ => false
    }
}

// claude code: every sleep hit is Snooze's sleep, and every bury hit is a pitfall, which buries on the ground and spikes in the air
fn forced_attr(attr: u64) -> u64 {
    const SLEEP: u64 = hash40("collision_attr_sleep");
    const BURY: u64 = hash40("collision_attr_bury");
    const BURY_F: u64 = hash40("collision_attr_bury_f");
    const BURY_R: u64 = hash40("collision_attr_bury_r");
    match attr {
        SLEEP => hash40("collision_attr_sleep_ex"),
        BURY | BURY_F | BURY_R => hash40("collision_attr_pit_fall"),
        _ => attr
    }
}

// ATTACK_ABS: throws and other set hits get the Aura multiplier
// and the throw is noted for later
#[skyline::hook(replace = smash::app::sv_animcmd::ATTACK_ABS)]
unsafe fn attack_abs_replace(lua_state: u64) {
    let mut l2c_agent = L2CAgent::new(lua_state);
    let mut params: Vec<L2CValue> = (0..16).map(|i| l2c_agent.pop_lua_stack(i + 1)).collect();
    l2c_agent.clear_lua_stack();
    let attacker = &mut *sv_system::battle_object_module_accessor(lua_state);
    // claude code: aura mode, throws and other set hits times Aura too, and rand_angle and rand_eff roll them (modes)
    let damage = params[2].get_f32() * modes::aura::power_mul(attacker);
    let angle = params[3].get_i32();
    params[2] = L2CValue::new_num(damage);
    params[3] = L2CValue::new_int(modes::rand_angle::rand_angle(angle) as u64);
    if let Some(attr) = modes::rand_eff::rand_eff(attacker, true) {
        params[12] = L2CValue::new_hash(attr);
    }
    params[12] = L2CValue::new_hash(forced_attr(params[12].get_hash().hash));
    if params[0].get_i32() == *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW {
        note_throw(attacker, damage, params[4].get_i32() as f32, params[5].get_i32() as f32, params[6].get_i32() as f32);
    }
    for param in params.iter_mut() {
        l2c_agent.push_lua_stack(param);
    }
    original!()(lua_state);
}

// claude code: AttackModule's set_attack, which every hitbox goes through, scripted or set by a status (offset and
// signature from HDR's attack_module_set_attack). rand_angle rolls the angle and marks the hitbox inescapable again
// by the new one; rand_eff rolls the collision attribute and sets what it needs to work (modes)
#[skyline::hook(offset = 0x3dc180)]
unsafe fn attack_module_set_attack(module: u64, id: i32, group: i32, data: &mut smash_rs::app::AttackData) {
    let boma = &mut **(module as *mut *mut BattleObjectModuleAccessor).add(1);
    let angle = modes::rand_angle::rand_angle(data.vector);
    if angle != data.vector {
        data.vector = angle;
        crate::fighters::common::general_statuses::damage::mark_inescapable(boma, id, angle >= 362 || data.r_fix > 0);
    }
    let attr = modes::rand_eff::rand_eff(boma, false);
    if let Some(attr) = attr {
        data.attr = smash_rs::phx::Hash40(attr);
    }
    data.attr = smash_rs::phx::Hash40(forced_attr(data.attr.0));
    original!()(module, id, group, data);
    if let Some(attr) = attr {
        modes::rand_eff::rand_eff_values(boma, id, attr, data.power);
    }
}

// claude code: CATCH: aura mode, a tether's grab boxes take the tether's size (modes). any other grab goes by untouched
#[skyline::hook(replace = smash::app::sv_animcmd::CATCH)]
unsafe fn catch_replace(lua_state: u64) {
    let boma = &mut *sv_system::battle_object_module_accessor(lua_state);
    if modes::aura::is_tether_grab(boma) {
        let mut l2c_agent = L2CAgent::new(lua_state);
        let mut params: Vec<L2CValue> = (0..11).map(|i| l2c_agent.pop_lua_stack(i + 1)).collect();
        l2c_agent.clear_lua_stack();
        modes::aura::tether_grab(boma, &mut params);
        for param in params.iter_mut() {
            l2c_agent.push_lua_stack(param);
        }
    }
    original!()(lua_state);
}

// hdr: this and attack_module_set_power_hook_pattern are HDR's (fighters/common/src/function_hooks/attack.rs)
#[skyline::hook(offset = 0x46b648, inline)]
unsafe fn get_hitstop_mul(ctx: &mut skyline::hooks::InlineCtx) {
    if ctx.registers[1].w() == 0x2 {
        let hitstop_mul: f32 = 1.0;
        ctx.registers_f[0].set_s(hitstop_mul)
    }
}

// sets the attack power multiplier read at this point to 1.0
#[skyline::hook(offset = 0x3dd688, inline)]
unsafe extern "C" fn attack_module_set_power_hook_pattern(ctx: &mut skyline::hooks::InlineCtx) {
    ctx.registers_f[2].set_s(1.0);
}

// claude code: a throw hit on the fighter this one holds (capture link) keeps its numbers on them, for
// a grab slam's lying time (general_statuses/down.rs)
unsafe fn note_throw(attacker: *mut BattleObjectModuleAccessor, damage: f32, kbg: f32, fkb: f32, bkb: f32) {
    if !(*attacker).is_fighter() {
        return;
    }
    let id = LinkModule::get_node_object_id(attacker, *LINK_NO_CAPTURE) as u32;
    if id == *BATTLE_OBJECT_ID_INVALID as u32 || !sv_battle_object::is_active(id) {
        return;
    }
    let victim = sv_battle_object::module_accessor(id);
    if (*victim).is_fighter() {
        crate::fighters::common::general_statuses::down::note_throw(victim, damage, kbg, fkb, bkb);
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        attack_replace,
        attack_abs_replace,
        attack_module_set_attack,
        catch_replace,
        get_hitstop_mul,
        attack_module_set_power_hook_pattern
    );
}
