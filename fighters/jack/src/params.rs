// Arsene's values for the four specials: (list, field, value), handed out while Arsene is out (config::stance_params).
// throw_map_coll_joint, a bone name, isn't here: it stays in row 1 of vl.prc
use super::*;
use config::Param::{Float, Int};

const SPECIAL_N: u64 = hash40("param_special_n");
const SPECIAL_S: u64 = hash40("param_special_s");
const SPECIAL_HI: u64 = hash40("param_special_hi");
const SPECIAL_LW: u64 = hash40("param_special_lw");

pub const ARSENE: &[(u64, u64, Param)] = &[
    (SPECIAL_N, hash40("rapid_count"), Int(3)),
    (SPECIAL_N, hash40("stick_frame"), Int(22)),
    (SPECIAL_N, hash40("air_accel_y"), Float(0.045)),
    (SPECIAL_N, hash40("landing_frame"), Int(13)),
    (SPECIAL_N, hash40("escape_num_max"), Int(4)),
    (SPECIAL_N, hash40("start_speed_mul_x"), Float(0.8)),
    (SPECIAL_N, hash40("air_speed_y_stable"), Float(1.2)),
    (SPECIAL_N, hash40("air_barrage_accel_y"), Float(0.06)),
    (SPECIAL_N, hash40("rapid_count_barrage"), Int(3)),
    (SPECIAL_N, hash40("air_barrage_loop_max"), Int(4)),
    (SPECIAL_N, hash40("air_barrage_y_stable"), Float(1.5)),
    (SPECIAL_N, hash40("air_start_speed_mul_y"), Float(0.5)),
    (SPECIAL_N, hash40("barrage_landing_frame"), Int(20)),
    (SPECIAL_N, 0x1639f1d7de, Int(5)),
    (SPECIAL_N, hash40("escape_b_hit_xlu_frame"), Int(4)),
    (SPECIAL_N, hash40("rapid_count_barrage_lw"), Int(2)),
    (SPECIAL_N, hash40("barrage_interval_frame"), Int(48)),
    (SPECIAL_N, hash40("escape_f_hit_xlu_frame"), Int(3)),
    (SPECIAL_N, hash40("air_barrage_accel_mul_x"), Float(1.05)),
    (SPECIAL_N, hash40("barrage_interval_frame2"), Int(48)),
    (SPECIAL_N, hash40("jump_barrage_speed_max_x"), Float(1.0)),
    (SPECIAL_N, hash40("escape_air_hit_xlu_frame"), Int(4)),
    (SPECIAL_N, hash40("escape_f_hit_normal_frame"), Int(10)),
    (SPECIAL_N, hash40("escape_b_hit_normal_frame"), Int(10)),
    (SPECIAL_N, hash40("jump_barrage_landing_frame"), Int(14)),
    (SPECIAL_N, hash40("escape_air_hit_normal_frame"), Int(12)),
    (SPECIAL_N, hash40("air_barrage_speed_max_mul_x"), Float(1.05)),
    (SPECIAL_N, hash40("escape_f_penalty_motion_rate"), Float(1.8)),
    (SPECIAL_N, hash40("escape_b_penalty_motion_rate"), Float(1.8)),
    (SPECIAL_N, hash40("air_barrage_lw_landing_frame"), Int(10)),
    (SPECIAL_N, hash40("escape_air_penalty_motion_rate"), Float(1.5)),
    (SPECIAL_N, hash40("jump_barrage_accel_x_stick_mul"), Float(0.05)),
    (SPECIAL_N, hash40("escape_f_penalty_hit_xlu_frame"), Int(9)),
    (SPECIAL_N, hash40("escape_b_penalty_hit_xlu_frame"), Int(10)),
    (SPECIAL_N, hash40("escape_air_penalty_hit_xlu_frame"), Int(8)),
    (SPECIAL_N, hash40("escape_b_penalty_hit_normal_frame"), Int(5)),
    (SPECIAL_N, hash40("escape_f_penalty_hit_normal_frame"), Int(5)),
    (SPECIAL_N, hash40("escape_air_penalty_hit_normal_frame"), Int(4)),
    (SPECIAL_S, hash40("accel_y"), Float(0.05)),
    (SPECIAL_S, hash40("speed_max_y"), Float(1.4)),
    (SPECIAL_S, hash40("fire_offset_x"), Float(7.0)),
    (SPECIAL_S, hash40("fire_offset_y"), Float(16.0)),
    (SPECIAL_S, hash40("air_start_speed_mul_y"), Float(0.5)),
    (SPECIAL_S, hash40("air_start_speed_mul_x"), Float(0.65)),
    (SPECIAL_HI, hash40("accel_y"), Float(0.07)),
    (SPECIAL_HI, hash40("accel_x"), Float(0.02)),
    (SPECIAL_HI, hash40("wire_speed"), Float(0.0)),
    (SPECIAL_HI, hash40("rush_speed"), Float(4.3)),
    (SPECIAL_HI, hash40("rush_angle"), Float(75.0)),
    (SPECIAL_HI, hash40("rush_stick"), Float(0.85)),
    (SPECIAL_HI, hash40("lr_stick_x"), Float(0.25)),
    (SPECIAL_HI, hash40("wire_length"), Float(0.0)),
    (SPECIAL_HI, hash40("start_x_mul"), Float(0.0)),
    (SPECIAL_HI, hash40("start_x_mul2"), Float(0.5)),
    (SPECIAL_HI, hash40("stop_y_frame"), Int(3)),
    (SPECIAL_HI, hash40("rush_angle_b"), Float(90.0)),
    (SPECIAL_HI, hash40("landing_frame"), Int(30)),
    (SPECIAL_HI, hash40("start_speed_y"), Float(0.0)),
    (SPECIAL_HI, hash40("wire_speed_back"), Float(0.0)),
    (SPECIAL_HI, hash40("rush_brake_frame"), Int(3)),
    (SPECIAL_HI, hash40("end_speed_rate_x"), Float(0.2)),
    (SPECIAL_HI, hash40("rush_angle_max_f"), Float(-15.0)),
    (SPECIAL_HI, hash40("end_speed_rate_y"), Float(0.12)),
    (SPECIAL_HI, hash40("rush_angle_max_b"), Float(20.0)),
    (SPECIAL_HI, hash40("capture_cut_speed"), Float(0.0)),
    (SPECIAL_HI, 0x1286b5ed52, Float(0.0)),
    (SPECIAL_HI, hash40("capture_cut_damage"), Float(0.0)),
    (SPECIAL_HI, hash40("hit_stop_frame_item"), Int(0)),
    (SPECIAL_HI, hash40("wire_speed_pull_item"), Float(0.0)),
    (SPECIAL_HI, hash40("pull_stop_frame_limit"), Int(0)),
    (SPECIAL_HI, hash40("hit_stop_frame_fighter"), Int(0)),
    (SPECIAL_HI, hash40("item_pickup_wire_length"), Float(0.0)),
    (SPECIAL_HI, hash40("wire_speed_pull_fighter"), Float(0.0)),
    (SPECIAL_HI, hash40("throw_map_coll_offset_z"), Float(0.0)),
    (SPECIAL_HI, hash40("throw_map_coll_offset_x"), Float(0.0)),
    (SPECIAL_HI, hash40("throw_map_coll_offset_y"), Float(0.0)),
    (SPECIAL_HI, 0x19ef5941a7, Float(0.0)),
    (SPECIAL_LW, hash40("hold_frame"), Int(0)),
    (SPECIAL_LW, hash40("air_accel_y"), Float(0.0)),
    (SPECIAL_LW, hash40("hit_stop_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("attack_accel_y"), Float(0.0)),
    (SPECIAL_LW, hash40("hit_damage_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("shield_offset_z"), Float(-1.7)),
    (SPECIAL_LW, hash40("shield_offset_y"), Float(7.5)),
    (SPECIAL_LW, hash40("attack_stop_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("lw2_air_brake_x"), Float(0.0025)),
    (SPECIAL_LW, hash40("air_speed_max_y"), Float(0.0)),
    (SPECIAL_LW, hash40("lw2_air_accel_y"), Float(0.07)),
    (SPECIAL_LW, hash40("rebel_gauge_add"), Float(0.0)),
    (SPECIAL_LW, hash40("damage_shake_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("guard_rebel_gauge"), Float(0.0)),
    (SPECIAL_LW, hash40("start_speed_mul_x"), Float(0.0)),
    (SPECIAL_LW, hash40("shield_radius_size"), Float(10.0)),
    (SPECIAL_LW, hash40("reflector_life_mul"), Float(0.7)),
    (SPECIAL_LW, hash40("counter_stop_frame"), Int(17)),
    (SPECIAL_LW, hash40("reflector_offset1_z"), Float(-0.75)),
    (SPECIAL_LW, hash40("reflector_offset2_z"), Float(-0.75)),
    (SPECIAL_LW, hash40("reflector_speed_mul"), Float(1.9)),
    (SPECIAL_LW, hash40("reflector_offset1_y"), Float(7.5)),
    (SPECIAL_LW, hash40("reflector_offset2_y"), Float(7.5)),
    (SPECIAL_LW, hash40("lw2_air_speed_max_y"), Float(1.2)),
    (SPECIAL_LW, hash40("air_damage_shake_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("air_start_speed_mul_y"), Float(0.0)),
    (SPECIAL_LW, hash40("lw2_start_speed_mul_x"), Float(0.3)),
    (SPECIAL_LW, hash40("reflector_radius_size"), Float(12.25)),
    (SPECIAL_LW, hash40("lw2_counter_air_accel_y"), Float(0.005)),
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(1.6)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(12.0)),
    (SPECIAL_LW, hash40("counter_attack_power_max"), Float(50.0)),
    (SPECIAL_LW, hash40("lw2_air_start_speed_max_y"), Float(0.4)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(1.6)),
    (SPECIAL_LW, hash40("reflector_attack_power_max"), Float(50.0)),
    (SPECIAL_LW, hash40("lw2_counter_air_speed_max_y"), Float(0.6)),
    (SPECIAL_LW, hash40("lw2_counter_air_speed_mul_y"), Float(0.05)),
    (SPECIAL_LW, hash40("counter_attack_power_max_enemy"), Float(50.0)),
];

// what the counter customs change while Arsene is out. the rest stays ARSENE's
// Exploding Guard
pub const EXPLODING: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("lw2_air_accel_y"), Float(0.0175)),
];

// Ambush Guard
pub const AMBUSH: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(2.182)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(16.36)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(2.182)),
];

// Paralyzing Guard
pub const PARALYZING: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(0.0)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(0.0)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(0.1778)),
];

// Smash Guard
pub const SMASH: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(2.0)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(18.0)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(2.0)),
];

// Compact Guard
pub const COMPACT: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(0.9845)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(4.8)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(0.9845)),
];

// Dash Guard
pub const DASH: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(1.355)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(8.4)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(1.355)),
];

// Easy Guard
pub const EASY: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("lw2_air_brake_x"), Float(0.003)),
    (SPECIAL_LW, hash40("lw2_air_accel_y"), Float(0.04375)),
    (SPECIAL_LW, hash40("lw2_air_speed_max_y"), Float(1.1)),
    (SPECIAL_LW, hash40("lw2_start_speed_mul_x"), Float(0.27)),
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(0.9333)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(6.0)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(0.9333)),
    (SPECIAL_LW, hash40("lw2_counter_air_speed_max_y"), Float(0.55)),
];

// Iai Guard
pub const IAI: &[(u64, u64, Param)] = &[
    (SPECIAL_LW, hash40("counter_attack_power_mul"), Float(1.733)),
    (SPECIAL_LW, hash40("counter_attack_power_min"), Float(9.0)),
    (SPECIAL_LW, hash40("reflector_attack_power_mul"), Float(1.733)),
];
