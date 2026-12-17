// claude code: the pluck and throw customs' Pikmin params: the game's per-colour rows have no custom values
use super::*;
use config::{Param, Special};

// Some for a param a custom changes
pub unsafe fn params(boma: *mut BattleObjectModuleAccessor, _owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == smash::hash40("param_pikmin") {
        return whole(boma, param_hash);
    }
    if param_type != smash::hash40("param_pikmin_particular") || utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_WEAPON {
        return None;
    }
    // red, yellow, blue, white, purple
    let colour = WorkModule::get_int(boma, *WEAPON_PIKMIN_PIKMIN_INSTANCE_WORK_ID_INT_VARIATION).clamp(0, 4) as usize;
    match (config::custom_number(boma, Special::Neutral), param_hash) {
        (2, h) if h == smash::hash40("hp") => [Some(Param::Int(68)), Some(Param::Int(68)), Some(Param::Int(90)), Some(Param::Int(56)), Some(Param::Int(124))][colour],
        (3, h) if h == smash::hash40("hp") => [Some(Param::Int(2)), Some(Param::Int(2)), Some(Param::Int(3)), Some(Param::Int(2)), Some(Param::Int(4))][colour],
        (2, h) if h == smash::hash40("follow_walk_speed_accel") => [Some(Param::Float(0.035)), Some(Param::Float(0.035)), Some(Param::Float(0.035)), Some(Param::Float(0.0473)), Some(Param::Float(0.028))][colour],
        (3, h) if h == smash::hash40("follow_walk_speed_accel") => [Some(Param::Float(0.075)), Some(Param::Float(0.075)), Some(Param::Float(0.075)), Some(Param::Float(0.1013)), Some(Param::Float(0.06))][colour],
        (2, h) if h == smash::hash40("turn_on_jump_cliff_jump") => [Some(Param::Float(2.6005)), Some(Param::Float(2.6005)), Some(Param::Float(2.6005)), Some(Param::Float(2.6005)), Some(Param::Float(2.6005))][colour],
        (3, h) if h == smash::hash40("turn_on_jump_cliff_jump") => [Some(Param::Float(2.9995)), Some(Param::Float(2.9995)), Some(Param::Float(2.9995)), Some(Param::Float(2.9995)), Some(Param::Float(2.9995))][colour],
        (2, h) if h == smash::hash40("gravity_accel") => [Some(Param::Float(0.1001)), Some(Param::Float(0.1001)), Some(Param::Float(0.1001)), Some(Param::Float(0.143)), Some(Param::Float(0.1287))][colour],
        (2, h) if h == smash::hash40("gravity_limit_speed") => [Some(Param::Float(1.8)), Some(Param::Float(1.8)), Some(Param::Float(1.8)), Some(Param::Float(1.74)), Some(Param::Float(2.04))][colour],
        (2, h) if h == smash::hash40("autonomy_walk_speed_limit") => [Some(Param::Float(1.4079)), Some(Param::Float(1.4079)), Some(Param::Float(1.4079)), Some(Param::Float(1.6606)), Some(Param::Float(1.1913))][colour],
        (3, h) if h == smash::hash40("autonomy_walk_speed_limit") => [Some(Param::Float(1.6243)), Some(Param::Float(1.6243)), Some(Param::Float(1.6243)), Some(Param::Float(1.9159)), Some(Param::Float(1.3744))][colour],
        (2, h) if h == smash::hash40("follow_dash_speed") => [Some(Param::Float(1.3007)), Some(Param::Float(1.3007)), Some(Param::Float(1.3007)), Some(Param::Float(1.5341)), Some(Param::Float(1.1005))][colour],
        (3, h) if h == smash::hash40("follow_dash_speed") => [Some(Param::Float(1.6243)), Some(Param::Float(1.6243)), Some(Param::Float(1.6243)), Some(Param::Float(1.9159)), Some(Param::Float(1.3744))][colour],
        (2, h) if h == smash::hash40("catch_speed_x") => [Some(Param::Float(1.5417)), Some(Param::Float(1.5417)), Some(Param::Float(1.5417)), Some(Param::Float(1.713)), Some(Param::Float(1.3704))][colour],
        (3, h) if h == smash::hash40("catch_speed_x") => [Some(Param::Float(1.5417)), Some(Param::Float(1.5417)), Some(Param::Float(1.5417)), Some(Param::Float(1.713)), Some(Param::Float(1.3704))][colour],
        (2, h) if h == smash::hash40("catch_accel_x") => [Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04))][colour],
        (3, h) if h == smash::hash40("catch_accel_x") => [Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04)), Some(Param::Float(0.04))][colour],
        (2, h) if h == smash::hash40("catch_speed_brake_x") => [Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1))][colour],
        (3, h) if h == smash::hash40("catch_speed_brake_x") => [Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1))][colour],
        (2, h) if h == smash::hash40("catch_speed_limit_x") => [Some(Param::Float(1.9278)), Some(Param::Float(1.9278)), Some(Param::Float(1.9278)), Some(Param::Float(2.142)), Some(Param::Float(1.7136))][colour],
        (3, h) if h == smash::hash40("catch_speed_limit_x") => [Some(Param::Float(1.9278)), Some(Param::Float(1.9278)), Some(Param::Float(1.9278)), Some(Param::Float(2.142)), Some(Param::Float(1.7136))][colour],
        (2, h) if h == smash::hash40("catch_dash_speed_x") => [Some(Param::Float(1.4196)), Some(Param::Float(1.4196)), Some(Param::Float(1.4196)), Some(Param::Float(1.5288)), Some(Param::Float(1.274))][colour],
        (3, h) if h == smash::hash40("catch_dash_speed_x") => [Some(Param::Float(1.4196)), Some(Param::Float(1.4196)), Some(Param::Float(1.4196)), Some(Param::Float(1.5288)), Some(Param::Float(1.274))][colour],
        (2, h) if h == smash::hash40("catch_dash_accel_x") => [Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03))][colour],
        (3, h) if h == smash::hash40("catch_dash_accel_x") => [Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03)), Some(Param::Float(0.03))][colour],
        (2, h) if h == smash::hash40("catch_dash_speed_brake_x") => [Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1))][colour],
        (3, h) if h == smash::hash40("catch_dash_speed_brake_x") => [Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1)), Some(Param::Float(0.1))][colour],
        (2, h) if h == smash::hash40("catch_dash_speed_limit_x") => [Some(Param::Float(1.7745)), Some(Param::Float(1.7745)), Some(Param::Float(1.7745)), Some(Param::Float(1.911)), Some(Param::Float(1.5925))][colour],
        (3, h) if h == smash::hash40("catch_dash_speed_limit_x") => [Some(Param::Float(1.7745)), Some(Param::Float(1.7745)), Some(Param::Float(1.7745)), Some(Param::Float(1.911)), Some(Param::Float(1.5925))][colour],
        (2, h) if h == smash::hash40("catch_failure_wait_frame") => [Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1))][colour],
        (3, h) if h == smash::hash40("catch_failure_wait_frame") => [Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1)), Some(Param::Int(1))][colour],
        (2, h) if h == smash::hash40("autonomy_walk_speed_accel") => [Some(Param::Float(0.0204)), Some(Param::Float(0.0204)), Some(Param::Float(0.0204)), Some(Param::Float(0.0272)), Some(Param::Float(0.0122))][colour],
        (2, h) if h == smash::hash40("autonomy_walk_speed_stable") => [Some(Param::Float(1.08)), Some(Param::Float(1.08)), Some(Param::Float(1.08)), Some(Param::Float(1.224)), Some(Param::Float(0.864))][colour],
        (3, h) if h == smash::hash40("autonomy_walk_speed_stable") => [Some(Param::Float(1.2)), Some(Param::Float(1.2)), Some(Param::Float(1.2)), Some(Param::Float(1.36)), Some(Param::Float(0.96))][colour],
        (2, h) if h == smash::hash40("jump_speed") => [Some(Param::Float(2.5)), Some(Param::Float(2.5)), Some(Param::Float(2.5)), Some(Param::Float(2.7885)), Some(Param::Float(2.4038))][colour],
        (3, h) if h == smash::hash40("jump_speed") => [Some(Param::Float(2.5)), Some(Param::Float(2.5)), Some(Param::Float(2.5)), Some(Param::Float(2.7885)), Some(Param::Float(2.4038))][colour],
        _ => None
    }
}

// the values all colours share
unsafe fn whole(boma: *mut BattleObjectModuleAccessor, param_hash: u64) -> Option<Param> {
    if param_hash == smash::hash40("pull_out_speed_x") && config::custom_number(boma, Special::Neutral) == 3 {
        return Some(Param::Float(0.18));
    }
    if param_hash == smash::hash40("pull_out_speed_y") && config::custom_number(boma, Special::Neutral) == 2 {
        return Some(Param::Float(1.8));
    }
    if param_hash == smash::hash40("pull_out_speed_y") && config::custom_number(boma, Special::Neutral) == 3 {
        return Some(Param::Float(2.8));
    }
    if param_hash == smash::hash40("autonomy_dead_frame") && config::custom_number(boma, Special::Neutral) == 3 {
        return Some(Param::Int(150));
    }
    if param_hash == smash::hash40("autonomy_blink_frame") && config::custom_number(boma, Special::Neutral) == 3 {
        return Some(Param::Int(90));
    }
    if param_hash == smash::hash40("special_s_cling_frame") && config::custom_number(boma, Special::Side) == 2 {
        return Some(Param::Int(400));
    }
    if param_hash == smash::hash40("special_s_lever_clatter_frame") && config::custom_number(boma, Special::Side) == 2 {
        return Some(Param::Int(5));
    }
    if param_hash == smash::hash40("special_s_damage_remove_rate") && config::custom_number(boma, Special::Side) == 2 {
        return Some(Param::Int(90));
    }
    if param_hash == smash::hash40("throw_flick_mul_x") && config::custom_number(boma, Special::Side) == 2 {
        return Some(Param::Float(1.1));
    }
    if param_hash == smash::hash40("throw_flick_mul_x") && config::custom_number(boma, Special::Side) == 3 {
        return Some(Param::Float(1.1));
    }
    if param_hash == smash::hash40("throw_speed_x_mul") && config::custom_number(boma, Special::Side) == 3 {
        return Some(Param::Float(0.95));
    }
    if param_hash == smash::hash40("special_lw_comp_frame_min") && config::custom_number(boma, Special::Down) == 2 {
        return Some(Param::Int(50));
    }
    if param_hash == smash::hash40("special_lw_comp_frame_min") && config::custom_number(boma, Special::Down) == 3 {
        return Some(Param::Int(33));
    }
    None
}
