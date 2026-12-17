// claude code: Spin Charge runs the side special's dash and spin jump. its own numbers stay the usual ones, whatever side custom is picked
use super::*;
use config::Param;
use super::acmd::specials::from_spin_charge;

// the side special's usual value for every field its customs change
const USUAL: &[(&str, Param)] = &[
    ("special_s_hold_frame_min", Param::Int(10)),
    ("special_s_hold_frame_max", Param::Int(40)),
    ("special_s_dash_speed_y", Param::Float(4.0)),
    ("special_s_dash_air_speed_y", Param::Float(4.0)),
    ("special_s_dash_hop_accel_y", Param::Float(0.65)),
    ("special_s_dash_hop_max_y", Param::Float(2.4)),
    ("special_s_dash_hop_accel_mul_frame", Param::Int(14)),
    ("special_s_dash_speed", Param::Float(1.5)),
    ("special_s_dash_x_speed_mul", Param::Float(0.3)),
    ("special_s_turn_fail_speed", Param::Float(1.8)),
    ("special_s_end_brake", Param::Float(0.09)),
    ("special_s_dash_stop_speed", Param::Float(0.3)),
    ("special_s_dash_attack_power_min", Param::Float(7.0)),
    ("special_s_dash_attack_power_max", Param::Float(11.2)),
    ("special_s_dash_contine_frame", Param::Int(110)),
    ("special_s_inflict_dec_frame", Param::Int(12)),
    ("special_s_inflict_dec_speed", Param::Float(0.3)),
    ("spin_jump_speed_y_mul", Param::Float(1.1)),
    ("special_s_jump_aerial_speed_x_mul", Param::Float(0.5)),
];

// the usual side special params while a Spin Charge runs
pub unsafe fn spin_charge_params(boma: *mut BattleObjectModuleAccessor, _owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type != smash::hash40("param_special_s") || !from_spin_charge(boma) {
        return None;
    }
    USUAL.iter().find(|(field, _)| smash::hash40(field) == param_hash).map(|(_, value)| *value)
}
