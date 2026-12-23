use super::*;

// claude code: perma_oomph, perma_psych_up, perma_acceleratle and perma_bounce modes, Hero's buff spells always on for everyone.
// Hero casts his own over and over (fighters/brave/src/opff.rs), for these modes and for his edits of the same names. for
// everyone else, this file does what his native cast (FighterSpecializer_Brave::special_lw_active_command, main 0x85a9d0) does,
// with the numbers of his param_special_lw (vl.prc), since his own file isn't loaded without him:
// - Oomph and Psych Up: the numbered multiplier slots, as Monado Arts (Slots, mod.rs). Psych Up is for any attack, not just a
//   smash, and hitting with one uses it up: permanent, it's always there
// - Acceleratle: movement params, through the param hook (function_hooks/get_param.rs), and the knockback taken
// - Bounce: the reflector every fighter has for the Franklin Badge (main 0x663200), which is the one his spell turns on too
// - Psych Up's shield damage: the shield hit (main 0x63f8a0) only asks Hero for it, so psych_up_shield_damage does for the rest
pub const OOMPH: usize = 0;
pub const PSYCH_UP: usize = 1;
pub const ACCELERATLE: usize = 2;
pub const BOUNCE: usize = 3;
const INSTALL_COUNT: usize = config::PERMA_INSTALLS.len();

// Oomph: attack_up_attack_power_mul, attack_up_blow_mul, attack_up_damage_mul. Psych Up: charge_attack_power_mul,
// charge_blow_mul. Acceleratle: speed_up_blown_mul
const INSTALL_SLOTS: [Slots; INSTALL_COUNT] = [
    Slots { power: 1.6, reaction: 1.1, damage: 1.2, blown: 1.0 },
    Slots { power: 1.2, reaction: 1.2, damage: 1.0, blown: 1.0 },
    Slots { power: 1.0, reaction: 1.0, damage: 1.0, blown: 1.1 },
    Slots::NONE,
];

// Acceleratle's param multipliers. the jump speeds follow from the heights and gravity in the param hook
const SPEED_UP_PARAMS: [(u64, f32); 15] = [
    (hash40("walk_speed_max"), 2.0), (hash40("walk_accel_mul"), 2.0), // speed_up_walk_speed_mul
    (hash40("dash_speed"), 2.2), // speed_up_dash_speed_mul
    (hash40("run_speed_max"), 2.3), (hash40("run_accel_mul"), 2.3), // speed_up_run_speed_mul
    (hash40("ground_brake"), 2.1), // speed_up_ground_brake_mul
    (hash40("air_accel_x_mul"), 2.5), // speed_up_air_accel_x_mul
    (hash40("air_speed_x_stable"), 2.1), // speed_up_air_speed_x_mul
    (hash40("air_accel_y"), 1.25), (hash40("dive_speed_y"), 1.25), // speed_up_air_speed_y_mul
    (hash40("air_speed_y_stable"), 1.5), // speed_up_air_speed_y_stable
    (hash40("jump_y"), 1.6), (hash40("mini_jump_y"), 1.6), (hash40("jump_aerial_y"), 1.6), // speed_up_height_mul
    (hash40("passive_wall_jump_y_speed"), 1.38), // speed_up_passive_wall_jump_y_speed_mul
];

// Bounce: reflect_attack_mul, reflect_speed_mul, reflect_life_mul
const REFLECT_ATTACK_MUL: f32 = 1.5;
const REFLECT_SPEED_MUL: f32 = 1.4;
const REFLECT_LIFE_MUL: f32 = 1.1;

// Psych Up: charge_shield_damage_mul
const CHARGE_SHIELD_DAMAGE_MUL: f32 = 1.65;

// what shows each spell, all his own (main 0x85a9d0). Oomph's and Acceleratle's are common effects. Psych Up's and Bounce's are
// brave_charge_hold, brave_reflect and brave_reflect_flash, merged into romfs's ef_common.eff
const INSTALL_EFFECT: [&str; INSTALL_COUNT] = ["sys_special_attack_up", "sys_psych_up", "sys_special_speed_up", "sys_bounce"];
const REFLECT_FLASH: &str = "sys_bounce_flash";

// true when this spell of Hero's is permanent on the fighter: by its mode, or for Hero by his edit of the same name
pub unsafe fn is_perma_install(boma: &mut BattleObjectModuleAccessor, install: usize) -> bool {
    boma.is_fighter() && (
        (config::modes().perma_installs[install] && !is_results_screen())
        || (boma.kind() == *FIGHTER_KIND_BRAVE && config::has_edit(boma, config::PERMA_INSTALLS[install]))
    )
}

// true when any of the spells is permanent on this fighter
pub unsafe fn has_perma_install(boma: &mut BattleObjectModuleAccessor) -> bool {
    (0..INSTALL_COUNT).any(|install| is_perma_install(boma, install))
}

// true while a spell is on: Hero's by his own state, cast or permanent
unsafe fn is_install_on(boma: &mut BattleObjectModuleAccessor, install: usize) -> bool {
    if !boma.is_fighter() || boma.kind() != *FIGHTER_KIND_BRAVE {
        return is_perma_install(boma, install);
    }
    match install {
        OOMPH => boma.get_int(*FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_ATTACK_UP_FRAME) > 0,
        PSYCH_UP => boma.is_flag(*FIGHTER_BRAVE_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_CHARGE),
        ACCELERATLE => boma.get_int(*FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_SPEED_UP_FRAME) > 0,
        _ => boma.get_int(*FIGHTER_BRAVE_INSTANCE_WORK_ID_INT_SPECIAL_LW_REFLECT_FRAME) > 0
    }
}

// the multiplier slots of every spell on, multiplied together (fighter_slots, mod.rs)
pub unsafe fn install_slots(boma: &mut BattleObjectModuleAccessor) -> Slots {
    let mut slots = Slots::NONE;
    for (install, mul) in INSTALL_SLOTS.iter().enumerate() {
        if is_install_on(boma, install) {
            slots = slots.stack(*mul);
        }
    }
    slots
}

// true when this file changes the fighter's params: Acceleratle, but not Hero's, whose own code does it
unsafe fn has_speed_up_params(boma: &mut BattleObjectModuleAccessor) -> bool {
    config::modes().perma_installs[ACCELERATLE] && is_perma_install(boma, ACCELERATLE) && boma.kind() != *FIGHTER_KIND_BRAVE
}

// this fighter param under Acceleratle (mode_param, mod.rs)
pub unsafe fn install_param(boma: &mut BattleObjectModuleAccessor, param_type: u64, value: f32) -> f32 {
    if !has_speed_up_params(boma) {
        return value;
    }
    SPEED_UP_PARAMS.iter().find(|(hash, _)| *hash == param_type).map_or(value, |(_, mul)| value * mul)
}

// whether Acceleratle changes this fighter's jump heights and gravity (rebuilds_jumps, mod.rs)
pub unsafe fn install_rebuilds_jumps(boma: &mut BattleObjectModuleAccessor) -> bool {
    has_speed_up_params(boma)
}

// keeps the badge's reflector on. the game turns it off for a moment after it reflects something (BADGE_STOP_FRAME), and for
// good at its own checks for the badge, so it's asked for again whenever its flag is off
unsafe fn keep_reflector(boma: &mut BattleObjectModuleAccessor) {
    if boma.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_HIT_REFLECTOR) || boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_BADGE_STOP_FRAME) > 0 {
        return;
    }
    let group = *FIGHTER_REFLECTOR_GROUP_HIT;
    ReflectorModule::set_attack_mul(boma, REFLECT_ATTACK_MUL, group);
    ReflectorModule::set_speed_mul(boma, REFLECT_SPEED_MUL, group);
    ReflectorModule::set_life_mul(boma, REFLECT_LIFE_MUL, group);
    ReflectorModule::set_status_all(boma, ShieldStatus(*SHIELD_STATUS_NORMAL_GLOBAL), group);
    boma.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_HIT_REFLECTOR);
}

// Bounce's flash as it reflects something: the frame the badge's pause starts
unsafe fn reflect_flash(boma: &mut BattleObjectModuleAccessor) {
    let pause = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_BADGE_STOP_FRAME);
    let last = VarModule::get_int(boma.object(), vars::common::instance::BOUNCE_PAUSE);
    VarModule::set_int(boma.object(), vars::common::instance::BOUNCE_PAUSE, pause);
    if pause > last {
        let size = WorkModule::get_param_float(boma, hash40("effect_scale"), 0);
        follow_effect(boma, REFLECT_FLASH, Hash40::new("virtualcenter"), &Vector3f::zero(), &Vector3f::zero(), size);
    }
}

// a hit on a shield, with the damage it does there in s1 (x19 = the hit): more from a fighter with a permanent Psych Up. as with
// Hero's own, only from their body, not their projectiles
#[skyline::hook(offset = 0x63fcc0, inline)]
unsafe fn psych_up_shield_damage(ctx: &mut skyline::hooks::InlineCtx) {
    if !config::modes().perma_installs[PSYCH_UP] {
        return;
    }
    let log = *((ctx.registers[19].x() + 0x20) as *const *const u8);
    let Some(attacker) = active_fighter(*(log.add(0x24) as *const u32)) else { return };
    if attacker.kind() != *FIGHTER_KIND_BRAVE && is_perma_install(attacker, PSYCH_UP) {
        let damage = ctx.registers_f[1].s();
        ctx.registers_f[1].set_s(damage * CHARGE_SHIELD_DAMAGE_MUL);
    }
}

pub fn install() {
    skyline::install_hooks!(psych_up_shield_damage);
}

// every frame, every fighter but Hero (opff.rs): Bounce's reflector, and what shows each spell
pub unsafe extern "C" fn perma_installs_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !config::modes().perma_installs.contains(&true) || boma.kind() == *FIGHTER_KIND_BRAVE {
        return;
    }
    for (install, effect) in INSTALL_EFFECT.iter().enumerate() {
        if is_perma_install(boma, install) {
            keep_buff_effect(boma, vars::common::instance::INSTALL_EFFECT_OOMPH + install as i32, effect);
        }
    }
    if is_perma_install(boma, BOUNCE) && config::is_in_play(boma) {
        reflect_flash(boma);
        keep_reflector(boma);
    }
}
