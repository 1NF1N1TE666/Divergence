// claude code: the pluck and throw customs' Pikmin params: the game's per-colour rows have no custom values
use super::*;
use smash::hash40;
use config::{Param, Special};
use config::Param::{Float, Int};

const PARAM_PIKMIN: u64 = hash40("param_pikmin");
const PARAM_PIKMIN_PARTICULAR: u64 = hash40("param_pikmin_particular");

// param_pikmin_particular, neutral special: (param, custom, [red, yellow, blue, white, purple])
static BY_COLOUR: [(u64, u8, [Param; 5]); 35] = [
    (hash40("hp"), 2, [Int(68), Int(68), Int(90), Int(56), Int(124)]),
    (hash40("hp"), 3, [Int(2), Int(2), Int(3), Int(2), Int(4)]),
    (hash40("follow_walk_speed_accel"), 2, [Float(0.035), Float(0.035), Float(0.035), Float(0.0473), Float(0.028)]),
    (hash40("follow_walk_speed_accel"), 3, [Float(0.075), Float(0.075), Float(0.075), Float(0.1013), Float(0.06)]),
    (hash40("turn_on_jump_cliff_jump"), 2, [Float(2.6005), Float(2.6005), Float(2.6005), Float(2.6005), Float(2.6005)]),
    (hash40("turn_on_jump_cliff_jump"), 3, [Float(2.9995), Float(2.9995), Float(2.9995), Float(2.9995), Float(2.9995)]),
    (hash40("gravity_accel"), 2, [Float(0.1001), Float(0.1001), Float(0.1001), Float(0.143), Float(0.1287)]),
    (hash40("gravity_limit_speed"), 2, [Float(1.8), Float(1.8), Float(1.8), Float(1.74), Float(2.04)]),
    (hash40("autonomy_walk_speed_limit"), 2, [Float(1.4079), Float(1.4079), Float(1.4079), Float(1.6606), Float(1.1913)]),
    (hash40("autonomy_walk_speed_limit"), 3, [Float(1.6243), Float(1.6243), Float(1.6243), Float(1.9159), Float(1.3744)]),
    (hash40("follow_dash_speed"), 2, [Float(1.3007), Float(1.3007), Float(1.3007), Float(1.5341), Float(1.1005)]),
    (hash40("follow_dash_speed"), 3, [Float(1.6243), Float(1.6243), Float(1.6243), Float(1.9159), Float(1.3744)]),
    (hash40("catch_speed_x"), 2, [Float(1.5417), Float(1.5417), Float(1.5417), Float(1.713), Float(1.3704)]),
    (hash40("catch_speed_x"), 3, [Float(1.5417), Float(1.5417), Float(1.5417), Float(1.713), Float(1.3704)]),
    (hash40("catch_accel_x"), 2, [Float(0.04), Float(0.04), Float(0.04), Float(0.04), Float(0.04)]),
    (hash40("catch_accel_x"), 3, [Float(0.04), Float(0.04), Float(0.04), Float(0.04), Float(0.04)]),
    (hash40("catch_speed_brake_x"), 2, [Float(0.1), Float(0.1), Float(0.1), Float(0.1), Float(0.1)]),
    (hash40("catch_speed_brake_x"), 3, [Float(0.1), Float(0.1), Float(0.1), Float(0.1), Float(0.1)]),
    (hash40("catch_speed_limit_x"), 2, [Float(1.9278), Float(1.9278), Float(1.9278), Float(2.142), Float(1.7136)]),
    (hash40("catch_speed_limit_x"), 3, [Float(1.9278), Float(1.9278), Float(1.9278), Float(2.142), Float(1.7136)]),
    (hash40("catch_dash_speed_x"), 2, [Float(1.4196), Float(1.4196), Float(1.4196), Float(1.5288), Float(1.274)]),
    (hash40("catch_dash_speed_x"), 3, [Float(1.4196), Float(1.4196), Float(1.4196), Float(1.5288), Float(1.274)]),
    (hash40("catch_dash_accel_x"), 2, [Float(0.03), Float(0.03), Float(0.03), Float(0.03), Float(0.03)]),
    (hash40("catch_dash_accel_x"), 3, [Float(0.03), Float(0.03), Float(0.03), Float(0.03), Float(0.03)]),
    (hash40("catch_dash_speed_brake_x"), 2, [Float(0.1), Float(0.1), Float(0.1), Float(0.1), Float(0.1)]),
    (hash40("catch_dash_speed_brake_x"), 3, [Float(0.1), Float(0.1), Float(0.1), Float(0.1), Float(0.1)]),
    (hash40("catch_dash_speed_limit_x"), 2, [Float(1.7745), Float(1.7745), Float(1.7745), Float(1.911), Float(1.5925)]),
    (hash40("catch_dash_speed_limit_x"), 3, [Float(1.7745), Float(1.7745), Float(1.7745), Float(1.911), Float(1.5925)]),
    (hash40("catch_failure_wait_frame"), 2, [Int(1), Int(1), Int(1), Int(1), Int(1)]),
    (hash40("catch_failure_wait_frame"), 3, [Int(1), Int(1), Int(1), Int(1), Int(1)]),
    (hash40("autonomy_walk_speed_accel"), 2, [Float(0.0204), Float(0.0204), Float(0.0204), Float(0.0272), Float(0.0122)]),
    (hash40("autonomy_walk_speed_stable"), 2, [Float(1.08), Float(1.08), Float(1.08), Float(1.224), Float(0.864)]),
    (hash40("autonomy_walk_speed_stable"), 3, [Float(1.2), Float(1.2), Float(1.2), Float(1.36), Float(0.96)]),
    (hash40("jump_speed"), 2, [Float(2.5), Float(2.5), Float(2.5), Float(2.7885), Float(2.4038)]),
    (hash40("jump_speed"), 3, [Float(2.5), Float(2.5), Float(2.5), Float(2.7885), Float(2.4038)]),
];

// param_pikmin, the values all colours share: (param, special, custom, value)
static SHARED: [(u64, Special, u8, Param); 13] = [
    (hash40("pull_out_speed_x"), Special::Neutral, 3, Float(0.18)),
    (hash40("pull_out_speed_y"), Special::Neutral, 2, Float(1.8)),
    (hash40("pull_out_speed_y"), Special::Neutral, 3, Float(2.8)),
    (hash40("autonomy_dead_frame"), Special::Neutral, 3, Int(150)),
    (hash40("autonomy_blink_frame"), Special::Neutral, 3, Int(90)),
    (hash40("special_s_cling_frame"), Special::Side, 2, Int(400)),
    (hash40("special_s_lever_clatter_frame"), Special::Side, 2, Int(5)),
    (hash40("special_s_damage_remove_rate"), Special::Side, 2, Int(90)),
    (hash40("throw_flick_mul_x"), Special::Side, 2, Float(1.1)),
    (hash40("throw_flick_mul_x"), Special::Side, 3, Float(1.1)),
    (hash40("throw_speed_x_mul"), Special::Side, 3, Float(0.95)),
    (hash40("special_lw_comp_frame_min"), Special::Down, 2, Int(50)),
    (hash40("special_lw_comp_frame_min"), Special::Down, 3, Int(33)),
];

// Some for a param a custom changes
pub unsafe fn params(boma: *mut BattleObjectModuleAccessor, _owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == PARAM_PIKMIN {
        return SHARED.iter()
            .find(|(param, special, custom, _)| *param == param_hash && config::custom_number(boma, *special) == *custom)
            .map(|(_, _, _, value)| *value);
    }
    if param_type != PARAM_PIKMIN_PARTICULAR || utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_WEAPON {
        return None;
    }
    let number = config::custom_number(boma, Special::Neutral);
    let (_, _, values) = BY_COLOUR.iter().find(|(param, custom, _)| *param == param_hash && *custom == number)?;
    let colour = WorkModule::get_int(boma, *WEAPON_PIKMIN_PIKMIN_INSTANCE_WORK_ID_INT_VARIATION).clamp(0, 4) as usize;
    Some(values[colour])
}
