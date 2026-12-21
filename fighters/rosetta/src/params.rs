// Rosalina's custom params that the game keeps one row of: Luma's and the Star Bit's.

use super::*;
use smash::hash40;
use config::{Param, Special};
use config::Param::{Float, Int};

// (param, custom 2, custom 3)
type Row = (u64, Param, Param);

const PARAM_TICO: u64 = hash40("param_tico");
const PARAM_STARPIECE: u64 = hash40("param_starpiece");

static LUMA_N: [Row; 13] = [
    (hash40("special_n_frame_min"), Float(4.0), Float(82.0)),
    (hash40("special_n_frame_max"), Float(4.0), Float(85.0)),
    (hash40("special_n_speed_min"), Float(7.25), Float(0.341)),
    (hash40("special_n_speed_max"), Float(7.25), Float(0.859)),
    (hash40("special_n_decel_min"), Float(0.0), Float(0.0013)),
    (hash40("special_n_decel_max"), Float(0.0), Float(0.0025)),
    (hash40("special_n_attack_mul_min"), Float(1.0), Float(3.0)),
    (hash40("special_n_attack_mul_max"), Float(1.0), Float(22.0)),
    (hash40("special_n_reaction_mul_min"), Float(1.0), Float(0.8)),
    (hash40("special_n_reaction_mul_max"), Float(1.0), Float(0.85)),
    (hash40("special_n_ground_stop_frame"), Int(30), Int(5)),
    (hash40("special_n_hit_speed_mul"), Float(1.0), Float(0.75)),
    (hash40("special_n_hit_attack_mul"), Float(1.0), Float(0.75)),
];

static LUMA_S: [Row; 3] = [
    (hash40("special_s_interval_frame"), Int(300), Int(300)),
    (hash40("special_s_random_angle"), Float(35.0), Float(0.1)),
    (hash40("special_s_starpiece_num"), Int(1), Int(1)),
];

static STAR_BIT: [Row; 4] = [
    (hash40("life"), Int(100), Int(25)),
    (hash40("speed"), Float(0.6), Float(7.0)),
    (hash40("decel"), Float(0.006), Float(0.1)),
    (hash40("is_penetration"), Int(1), Int(0)),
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
    let (_, second, third) = table.iter().find(|(param, _, _)| *param == param_hash)?;
    match config::custom_number(rosalina(owner), special) {
        2 => Some(*second),
        3 => Some(*third),
        _ => None
    }
}

// the custom's value for a Luma or Star Bit param
unsafe fn custom_param(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type == PARAM_TICO {
        return find(owner, Special::Neutral, &LUMA_N, param_hash)
            .or_else(|| find(owner, Special::Side, &LUMA_S, param_hash));
    }
    if param_type == PARAM_STARPIECE {
        return find(owner, Special::Side, &STAR_BIT, param_hash);
    }
    None
}

// installs this file's hooks: Luma's kind too, in case the game counts Luma as the Star Bit's owner
pub fn install() {
    config::register_param_override(*FIGHTER_KIND_ROSETTA, custom_param);
    config::register_param_override(*WEAPON_KIND_ROSETTA_TICO, custom_param);
}
