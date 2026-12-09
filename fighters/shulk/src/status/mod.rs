// Shulk's status-side hooks: Sm4sh's Monado Arts stats on customs slots
use super::*;
use globals::*;
use config::Param;

// Sm4sh's default Monado Arts (vl group 13 on 1NF1N1TE's sheet), by Ultimate's param_special_n field.
// Fields Ultimate added (dash attack speed, shield art knockback dealt) go back to 1.0
const SM4SH_ARTS: &[(&str, Param)] = &[
    ("active_time_jump", Param::Float(16.0)),
    ("active_time_speed", Param::Float(16.0)),
    ("active_time_shield", Param::Float(16.0)),
    ("active_time_buster", Param::Float(16.0)),
    ("active_time_smash", Param::Float(16.0)),
    ("unavailable_time_jump", Param::Float(10.0)),
    ("unavailable_time_speed", Param::Float(10.0)),
    ("unavailable_time_shield", Param::Float(10.0)),
    ("unavailable_time_buster", Param::Float(10.0)),
    ("unavailable_time_smash", Param::Float(10.0)),
    ("jump_height_mul", Param::Float(2.0)),
    ("jump_air_speed_x_mul", Param::Float(1.5)),
    ("jump_air_speed_y_mul", Param::Float(1.3)),
    ("jump_air_speed_y_max_mul", Param::Float(1.22)),
    ("jump_cliff_jump_y_speed", Param::Float(1.3)),
    ("jump_special_hi_height_mul", Param::Float(1.3)),
    ("jump_damage_mul", Param::Float(1.22)),
    ("spd_walk_speed_mul", Param::Float(1.7)),
    ("spd_dash_speed_mul", Param::Float(1.7)),
    ("spd_dash_attack_speed_mul", Param::Float(1.0)),
    ("spd_run_speed_mul", Param::Float(1.7)),
    ("spd_ground_brake_mul", Param::Float(1.5)),
    ("spd_air_speed_x_mul", Param::Float(1.3)),
    ("spd_air_speed_y_mul", Param::Float(1.0)),
    ("spd_attack_power_mul", Param::Float(0.8)),
    ("spd_height_mul", Param::Float(0.77)),
    ("shield_damage_mul", Param::Float(0.67)),
    ("shield_blown_mul", Param::Float(0.78)),
    ("shield_endure_mul", Param::Float(1.5)),
    ("shield_endure_regen_mul", Param::Float(1.3)),
    ("shield_attack_power_mul", Param::Float(0.7)),
    ("shield_walk_speed_mul", Param::Float(0.6)),
    ("shield_dash_speed_mul", Param::Float(0.7)),
    ("shield_dash_attack_speed_mul", Param::Float(0.6)),
    ("shield_run_speed_mul", Param::Float(0.6)),
    ("shield_height_mul", Param::Float(0.8)),
    ("shield_air_speed_x_mul", Param::Float(0.6)),
    ("shield_blow_mul", Param::Float(1.0)),
    ("buster_attack_power_mul", Param::Float(1.4)),
    ("buster_damage_mul", Param::Float(1.13)),
    ("buster_blow_mul", Param::Float(0.68)),
    ("smash_blow_mul", Param::Float(1.18)),
    ("smash_attack_power_mul", Param::Float(0.5)),
    ("smash_blown_mul", Param::Float(1.07)),
];

// custom 1 on a customs slot: Sm4sh's default arts in place of Ultimate's row 0. Decisive and Hyper read rows 1/2
unsafe fn sm4sh_arts(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if boma != owner || param_type != hash40("param_special_n") {
        return None;
    }
    if !config::has_customs(owner) || config::custom_number(owner, Special::Neutral) != 1 {
        return None;
    }
    SM4SH_ARTS.iter().find(|(name, _)| hash40(name) == param_hash).map(|(_, value)| *value)
}

// registers the Monado Arts override
pub fn install_params() {
    config::register_param_override(*FIGHTER_KIND_SHULK, sm4sh_arts);
}

pub fn install(agent: &mut Agent) {}
