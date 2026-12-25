use super::*;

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
const RAND_STATS_MIN: f32 = 0.5;
const RAND_STATS_MAX: f32 = 2.0;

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
            mul = RAND_STATS_MIN + config::random_below(10001) as f32 / 10000.0 * (RAND_STATS_MAX - RAND_STATS_MIN);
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
            VarModule::set_float(boma.object(), vars::common::instance::RAND_STATS_MUL + index, RAND_STATS_MIN + config::random_below(10001) as f32 / 10000.0 * (RAND_STATS_MAX - RAND_STATS_MIN));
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
        VarModule::set_float(boma.object(), vars::common::instance::RAND_STATS_MUL + index, RAND_STATS_MIN + config::random_below(10001) as f32 / 10000.0 * (RAND_STATS_MAX - RAND_STATS_MIN));
    }
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(rand_stats_fighter_start)
        .install();
}
