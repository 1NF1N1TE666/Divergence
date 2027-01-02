// random modes: angles, hit effects, movement stats
use super::*;

// the angle a hitbox gets: the same one with the mode off or for 362 and up
pub unsafe fn rand_angle(angle: i32) -> i32 {
    if !config::modes().rand_angle || !(0..=361).contains(&angle) {
        return angle;
    }
    loop {
        let roll = smash::app::sv_math::rand(hash40("fighter"), 363);
        if roll != 360 && roll != angle && !(roll == 0 && angle == 360) {
            return roll;
        }
    }
}

const RAND_EFFS: [u64; 57] = [
    hash40("collision_attr_aura"),
    hash40("collision_attr_bind"),
    hash40("collision_attr_bind_extra"),
    hash40("collision_attr_bury"),
    hash40("collision_attr_bury_r"),
    hash40("collision_attr_coin"),
    hash40("collision_attr_curse_poison"),
    hash40("collision_attr_cutup"),
    hash40("collision_attr_cutup_metal"),
    hash40("collision_attr_cutup_poison"),
    hash40("collision_attr_death"),
    hash40("collision_attr_deathball"),
    hash40("collision_attr_deathscythe"),
    hash40("collision_attr_deep_sleep"),
    hash40("collision_attr_elec"),
    hash40("collision_attr_elec_whip"),
    hash40("collision_attr_fire"),
    hash40("collision_attr_fist_down"),
    hash40("collision_attr_fist_down2"),
    hash40("collision_attr_fist_down3"),
    hash40("collision_attr_flower"),
    hash40("collision_attr_grass"),
    hash40("collision_attr_grudge"),
    hash40("collision_attr_head_mushroom"),
    hash40("collision_attr_ice"),
    hash40("collision_attr_ink_hit"),
    hash40("collision_attr_item_hammer"),
    hash40("collision_attr_lay"),
    hash40("collision_attr_magic"),
    hash40("collision_attr_mario_local_coin"),
    hash40("collision_attr_marth_shield_breaker"),
    hash40("collision_attr_none"),
    hash40("collision_attr_normal"),
    hash40("collision_attr_normal_poison"),
    hash40("collision_attr_palutena_bullet"),
    hash40("collision_attr_paralyze"),
    hash40("collision_attr_paralyze_ghost"),
    hash40("collision_attr_pierce"),
    hash40("collision_attr_pit_fall"),
    hash40("collision_attr_punch"),
    hash40("collision_attr_purple"),
    hash40("collision_attr_rush"),
    hash40("collision_attr_saving"),
    hash40("collision_attr_saving_ken"),
    hash40("collision_attr_search"),
    hash40("collision_attr_sleep"),
    hash40("collision_attr_sleep_ex"),
    hash40("collision_attr_slip"),
    hash40("collision_attr_stab"),
    hash40("collision_attr_sting"),
    hash40("collision_attr_sting_bowarrow"),
    hash40("collision_attr_sting_flash"),
    hash40("collision_attr_stop"),
    hash40("collision_attr_taiyo_hit"),
    hash40("collision_attr_turn"),
    hash40("collision_attr_water"),
    hash40("collision_attr_whip"),
];

// these do nothing without a value set on the hitbox after it's made (rand_eff_values). throws can't carry one
const POISON_EFFS: [u64; 3] = [hash40("collision_attr_curse_poison"), hash40("collision_attr_cutup_poison"), hash40("collision_attr_normal_poison")];
const CRUMPLE_EFFS: [u64; 2] = [hash40("collision_attr_saving"), hash40("collision_attr_saving_ken")];
const INK_EFF: u64 = hash40("collision_attr_ink_hit");
// Inkling's own ink for damage: 10 on the rapid jab, about 15 a point up to 8 damage, then level around 120
const INK_PER_DAMAGE: f32 = 15.0;
const INK_MIN: f32 = 10.0;
const INK_MAX: f32 = 120.0;

// the collision attribute a hitbox or throw gets, None with the mode off or for one no fighter owns
pub unsafe fn rand_eff(boma: &mut BattleObjectModuleAccessor, is_throw: bool) -> Option<u64> {
    // true for a hitbox a fighter owns: theirs, or one whose object traces back to them
    if !config::modes().rand_eff || hit_owner(boma.battle_object_id).is_none() {
        return None;
    }
    loop {
        let attr = RAND_EFFS[smash::app::sv_math::rand(hash40("fighter"), RAND_EFFS.len() as i32) as usize];
        if !is_throw || !(POISON_EFFS.contains(&attr) || CRUMPLE_EFFS.contains(&attr) || attr == INK_EFF) {
            return Some(attr);
        }
    }
}

// the value a rolled attribute works by, set on a hitbox once it's made
pub unsafe fn rand_eff_values(boma: &mut BattleObjectModuleAccessor, id: i32, attr: u64, damage: f32) {
    if POISON_EFFS.contains(&attr) {
        // Joker's Eiha: 361 frames, a tick every 45, 1.0 damage each (HDR's element mode uses the same)
        AttackModule::set_poison_param(boma, id, 361, 45, 1.0, false);
    } else if CRUMPLE_EFFS.contains(&attr) {
        // Focus Attack's level, rolled evenly from 1 to 3: 1 doesn't crumple, 3 crumples longest. anyone's hitbox can hold it
        let level = *FIGHTER_RYU_SAVING_LV_1 + smash::app::sv_math::rand(hash40("fighter"), *FIGHTER_RYU_SAVING_LV_TERM);
        AttackModule::set_attack_level(boma, id, level as u8);
    } else if attr == INK_EFF {
        // the colour comes from the attacker's costume slot by itself
        AttackModule::set_ink_value(boma, id, (damage * INK_PER_DAMAGE).clamp(INK_MIN, INK_MAX));
    }
}

// claude code: rand_stats mode. every fighter's movement stats and weight (RAND_STATS, fighter_param) times a random 0.5 to
// 2.0, any number in between as likely. marked slots and clones too. the config word says when it rolls: match each
// match; ko each match and each stock lost; refresh (or none) each status, the first time that status reads the stat (status floats, cleared as a status starts, so a walk keeps
// its walk stats until it ends). the param hook asks rand_stat before the universal rules (function_hooks/get_param.rs)
const RAND_STATS: [u64; 24] = [
    hash40("walk_accel_mul"),
    hash40("walk_accel_add"),
    hash40("walk_speed_max"),
    hash40("ground_brake"),
    hash40("dash_speed"),
    hash40("run_accel_mul"),
    hash40("run_accel_add"),
    hash40("run_speed_max"),
    hash40("jump_speed_x"),
    hash40("jump_speed_x_mul"),
    hash40("jump_speed_x_max"),
    hash40("jump_aerial_speed_x_mul"),
    hash40("jump_y"),
    hash40("mini_jump_y"),
    hash40("jump_aerial_y"),
    hash40("air_accel_x_mul"),
    hash40("air_accel_x_add"),
    hash40("air_speed_x_stable"),
    hash40("air_brake_x"),
    hash40("air_accel_y"),
    hash40("air_speed_y_stable"),
    hash40("air_brake_y"),
    hash40("weight"),
    hash40("air_ground_speed_brake"),
];

// the param hook's question (function_hooks/get_param.rs): this fighter stat after its roll
pub unsafe fn rand_stat(boma: &mut BattleObjectModuleAccessor, param_type: u64, value: f32) -> f32 {
    let Some(roll) = config::modes().rand_stats else { return value };
    let Some(index) = RAND_STATS.iter().position(|hash| *hash == param_type) else { return value };
    if !boma.is_fighter() || !VarModule::has_var_module(boma.object()) {
        return value;
    }
    let object = boma.object();
    if roll == config::StatsRoll::Refresh {
        let id = vars::common::status::RAND_STATS_MUL + index as i32;
        let mut mul = VarModule::get_float(object, id);
        if mul <= 0.0 {
            mul = VarModule::get_float(boma.object(), vars::common::tuning::RAND_STATS_MIN) + config::random_below(10001) as f32 / 10000.0 * (VarModule::get_float(boma.object(), vars::common::tuning::RAND_STATS_MAX) - VarModule::get_float(boma.object(), vars::common::tuning::RAND_STATS_MIN));
            VarModule::set_float(object, id, mul);
        }
        return value * mul;
    }
    let mul = VarModule::get_float(object, vars::common::instance::RAND_STATS_MUL + index as i32);
    if mul > 0.0 { value * mul } else { value }
}

// whether jump heights or gravity may be rolled, so the jump speeds need working out again
pub unsafe fn rand_stats_rebuilds_jumps(boma: &mut BattleObjectModuleAccessor) -> bool {
    config::modes().rand_stats.is_some() && boma.is_fighter()
}

// a fighter starting a match: match and ko roll
unsafe extern "C" fn rand_stats_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if boma.is_fighter() && matches!(config::modes().rand_stats, Some(config::StatsRoll::Match | config::StatsRoll::Ko)) {
        VarModule::off_flag(boma.object(), vars::common::instance::RAND_STATS_KO);
        // a fresh multiplier for every stat, kept until the next match or KO
        for index in 0..RAND_STATS.len() as i32 {
            VarModule::set_float(boma.object(), vars::common::instance::RAND_STATS_MUL + index, VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MIN) + config::random_below(10001) as f32 / 10000.0 * (VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MAX) - VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MIN)));
        }
    }
}

// every frame, every fighter (opff.rs): on ko, a stock lost rolls again, once per KO
pub unsafe extern "C" fn rand_stats_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if config::modes().rand_stats != Some(config::StatsRoll::Ko) || !boma.is_fighter() {
        return;
    }
    let object = boma.object();
    if !boma.is_status(*FIGHTER_STATUS_KIND_DEAD) {
        VarModule::off_flag(object, vars::common::instance::RAND_STATS_KO);
        return;
    }
    if VarModule::is_flag(object, vars::common::instance::RAND_STATS_KO) {
        return;
    }
    VarModule::on_flag(object, vars::common::instance::RAND_STATS_KO);
    // a fresh multiplier for every stat, kept until the next match or KO
    for index in 0..RAND_STATS.len() as i32 {
        VarModule::set_float(boma.object(), vars::common::instance::RAND_STATS_MUL + index, VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MIN) + config::random_below(10001) as f32 / 10000.0 * (VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MAX) - VarModule::get_float(fighter.battle_object, vars::common::tuning::RAND_STATS_MIN)));
    }
}

// installs this file's hooks
pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(rand_stats_fighter_start)
        .install();
}
