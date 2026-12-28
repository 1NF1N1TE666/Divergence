// Limit's values for the specials it changes: (list, field, value), handed out while Limit is on (config::stance_params).
// critical_* is the hit zoom, which hooks.rs hands out, all but its two camera offsets (vanilla has them at 0)
use super::*;
use config::Param::{Float, Int};

const SPECIAL_N: u64 = hash40("param_special_n");
const SPECIAL_S: u64 = hash40("param_special_s");
const SPECIAL_HI: u64 = hash40("param_special_hi");

pub const LIMIT: &[(u64, u64, Param)] = &[
    (SPECIAL_N, hash40("shoot_y"), Float(2.0)),
    (SPECIAL_N, hash40("shoot_x"), Float(12.0)),
    (SPECIAL_N, hash40("hop_speed_y"), Float(0.8)),
    (SPECIAL_N, hash40("speed_x_mul"), Float(0.2)),
    (SPECIAL_N, hash40("attack_max_y"), Float(1.5)),
    (SPECIAL_N, hash40("attack_acl_y"), Float(0.06)),
    (SPECIAL_N, hash40("shoot_x_kirby"), Float(11.0)),
    (SPECIAL_N, hash40("shoot_y_kirby"), Float(2.0)),
    (SPECIAL_N, hash40("air_speed_x_mul"), Float(0.4)),
    (SPECIAL_N, hash40("air_speed_y_mul"), Float(0.65)),
    (SPECIAL_N, hash40("control_limit_mul_x"), Float(0.5)),
    (SPECIAL_S, hash40("air_s2_speed_y"), Float(0.1)),
    (SPECIAL_S, hash40("critical_frame"), Int(33)),
    (SPECIAL_S, hash40("air_s2_accel_y"), Float(0.01)),
    (SPECIAL_S, hash40("critical_1_on_1"), Int(1)),
    (SPECIAL_S, hash40("start_spd_x_mul"), Float(0.2)),
    (SPECIAL_S, hash40("start_spd_y_mul"), Float(1.0)),
    (SPECIAL_S, hash40("critical_zoom_rate"), Float(4.0)),
    (SPECIAL_S, hash40("air_s2_speed_max_y"), Float(0.1)),
    (SPECIAL_S, hash40("critical_slow_rate"), Int(4)),
    (SPECIAL_S, hash40("critical_zoom_in_frame"), Int(3)),
    (SPECIAL_S, hash40("critical_bg_only_frame"), Int(21)),
    (SPECIAL_S, hash40("critical_camera_offset_x"), Float(0.0)),
    (SPECIAL_S, hash40("critical_camera_offset_y"), Float(0.0)),
    (SPECIAL_HI, hash40("critical_frame"), Int(30)),
    (SPECIAL_HI, hash40("critical_1_on_1"), Int(1)),
    (SPECIAL_HI, hash40("hi2_hit_accel_y"), Float(0.0)),
    (SPECIAL_HI, hash40("lb_landing_frame"), Int(20)),
    (SPECIAL_HI, hash40("hi2_hit_fall_frame"), Int(60)),
    (SPECIAL_HI, hash40("critical_zoom_rate"), Float(4.0)),
    (SPECIAL_HI, hash40("special_hi_dir_mul"), Float(12.0)),
    (SPECIAL_HI, hash40("critical_slow_rate"), Int(2)),
    (SPECIAL_HI, hash40("hi2_hit_speed_max_y"), Float(0.0)),
    (SPECIAL_HI, hash40("special_hi_pass_mul"), Float(1.6)),
    (SPECIAL_HI, hash40("hi2_hit_fall_speed_y"), Float(0.0)),
    (SPECIAL_HI, hash40("special_hi_lr_stick_x"), Float(0.25)),
    (SPECIAL_HI, hash40("hi2_hit_landing_frame"), Int(0)),
    (SPECIAL_HI, hash40("special_hi_fall_x_mul"), Float(0.8)),
    (SPECIAL_HI, hash40("special_hi_dir_stick_x"), Float(0.625)),
    (SPECIAL_HI, hash40("special_air_hi_accel_y"), Float(0.5)),
    (SPECIAL_HI, hash40("critical_zoom_in_frame"), Int(3)),
    (SPECIAL_HI, hash40("critical_bg_only_frame"), Int(20)),
    (SPECIAL_HI, hash40("special_air_hi_pass_mul"), Float(1.85)),
    (SPECIAL_HI, hash40("special_hi_landing_frame"), Int(20)),
    (SPECIAL_HI, hash40("special_air_hi_start_x_mul"), Float(0.67)),
];
