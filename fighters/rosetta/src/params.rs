// Rosalina's custom params that the game keeps one row of: Luma's and the Star Bit's.

use super::*;
use config::{Param, Special};
use config::Param::{Float, Int};

// (param, custom 2, custom 3)
type Row = (&'static str, Param, Param);

const LUMA_N: [Row; 13] = [
    ("special_n_frame_min", Float(4.0), Float(82.0)),
    ("special_n_frame_max", Float(4.0), Float(85.0)),
    ("special_n_speed_min", Float(7.25), Float(0.341)),
    ("special_n_speed_max", Float(7.25), Float(0.859)),
    ("special_n_decel_min", Float(0.0), Float(0.0013)),
    ("special_n_decel_max", Float(0.0), Float(0.0025)),
    ("special_n_attack_mul_min", Float(1.0), Float(3.0)),
    ("special_n_attack_mul_max", Float(1.0), Float(22.0)),
    ("special_n_reaction_mul_min", Float(1.0), Float(0.8)),
    ("special_n_reaction_mul_max", Float(1.0), Float(0.85)),
    ("special_n_ground_stop_frame", Int(30), Int(5)),
    ("special_n_hit_speed_mul", Float(1.0), Float(0.75)),
    ("special_n_hit_attack_mul", Float(1.0), Float(0.75)),
];

const LUMA_S: [Row; 3] = [
    ("special_s_interval_frame", Int(300), Int(300)),
    ("special_s_random_angle", Float(35.0), Float(0.1)),
    ("special_s_starpiece_num", Int(1), Int(1)),
];

const STAR_BIT: [Row; 4] = [
    ("life", Int(100), Int(25)),
    ("speed", Float(0.6), Float(7.0)),
    ("decel", Float(0.006), Float(0.1)),
    ("is_penetration", Int(1), Int(0)),
];

// Rosalina, from herself, Luma or a Star Bit Luma made
pub unsafe fn rosalina(boma: *mut BattleObjectModuleAccessor) -> *mut BattleObjectModuleAccessor {
    let mut object = boma;
    for _ in 0..3 {
        match config::fighter_of(object) {
            Some(owner) if owner != object => object = owner,
            _ => break
        }
    }
    object
}

// this param's value in a table, for the custom she plays
unsafe fn find(owner: *mut BattleObjectModuleAccessor, special: Special, table: &[Row], param_hash: u64) -> Option<Param> {
    let number = config::custom_number(rosalina(owner), special);
    if number != 2 && number != 3 {
        return None;
    }
    let (_, second, third) = table.iter().find(|(name, _, _)| smash::hash40(name) == param_hash)?;
    Some(if number == 2 { *second } else { *third })
}

// the custom's value for a Luma or Star Bit param
unsafe fn custom_param(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == smash::hash40("param_tico") {
        return find(owner, Special::Neutral, &LUMA_N, param_hash)
            .or_else(|| find(owner, Special::Side, &LUMA_S, param_hash));
    }
    if param_type == smash::hash40("param_starpiece") {
        return find(owner, Special::Side, &STAR_BIT, param_hash);
    }
    None
}

// installs this file's hooks: Luma's kind too, in case the game counts Luma as the Star Bit's owner
pub fn install() {
    config::register_param_override(*FIGHTER_KIND_ROSETTA, custom_param);
    config::register_param_override(*WEAPON_KIND_ROSETTA_TICO, custom_param);
}
