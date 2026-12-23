use super::*;

// claude code: perma_deep_breathing mode, Wii Fit Trainer's Deep Breathing always on for everyone. she keeps her own buff up
// (fighters/wiifit/src/opff.rs), for this mode and for her edit of the same name. for everyone else, this file does what her
// native tick (main 0x12ab1f0, params 0x12ab820) does, with the best rates of her param_special_lw (vl.prc), since her own file
// isn't loaded without her

// damage dealt 0x1d3e7e27d6, taken 0x1d40887071, knockback taken 0x256d5d15ac
const BREATHING_SLOTS: Slots = Slots { power: 1.25, reaction: 1.0, damage: 0.9, blown: 1.0 };

// the param multipliers. gravity goes up without the jump speeds following, as on her
const BREATHING_PARAMS: [(u64, f32); 10] = [
    (hash40("walk_speed_max"), 1.2), (hash40("walk_accel_mul"), 1.2), // 0x1bc7bda96d
    (hash40("dash_speed"), 1.13), // 0x20ec3fb7d9
    (hash40("run_speed_max"), 1.13), (hash40("run_accel_mul"), 1.13), // 0x1fa3e7a2c8
    (hash40("ground_brake"), 1.13), // 0x2206378e6d
    (hash40("air_speed_x_stable"), 1.2), (hash40("air_accel_x_mul"), 1.2), // 0x213dc6f493
    (hash40("air_speed_y_stable"), 1.2), (hash40("air_accel_y"), 1.2), // 0x2100a6dd23
];

// her own effects (wiifit_fukushiki_ef to ef3, merged into romfs's ef_common.eff), as her native tick asks for them (main
// 0x12ab528 on): short ones, again and again. the bone, how high over it on her, and the frames between two
const BREATHING_EFFECTS: [(&str, &str, f32, i32); 3] = [
    ("sys_breathing", "waist", 0.0, 3),
    ("sys_breathing2", "top", 8.5, 3),
    ("sys_breathing3", "top", 0.0, 20),
];
// her effect_scale (fighter_param)
const WIIFIT_EFFECT_SCALE: f32 = 0.95;

// true when Deep Breathing is permanent on this fighter: by the mode, or for Wii Fit Trainer by her edit of the same name
pub unsafe fn is_perma_breathing(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && (
        (config::modes().perma_deep_breathing && !is_results_screen())
        || (boma.kind() == *FIGHTER_KIND_WIIFIT && config::has_edit(boma, "perma_deep_breathing"))
    )
}

// true when this file gives the fighter the buff: with the mode, everyone but her
unsafe fn is_breathing_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    config::modes().perma_deep_breathing && is_perma_breathing(boma) && boma.kind() != *FIGHTER_KIND_WIIFIT
}

// the buff's multiplier slots (fighter_slots, mod.rs). her own damage dealt goes by another slot, which her native tick sets
pub unsafe fn breathing_slots(boma: &mut BattleObjectModuleAccessor) -> Slots {
    if !is_perma_breathing(boma) {
        return Slots::NONE;
    }
    if boma.kind() == *FIGHTER_KIND_WIIFIT { Slots { power: 1.0, ..BREATHING_SLOTS } } else { BREATHING_SLOTS }
}

// this fighter param under the buff (mode_param, mod.rs)
pub unsafe fn breathing_param(boma: &mut BattleObjectModuleAccessor, param_type: u64, value: f32) -> f32 {
    if !is_breathing_fighter(boma) {
        return value;
    }
    BREATHING_PARAMS.iter().find(|(hash, _)| *hash == param_type).map_or(value, |(_, mul)| value * mul)
}

// every frame, every fighter but Wii Fit Trainer (opff.rs): what shows the buff
pub unsafe extern "C" fn perma_breathing_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_breathing_fighter(boma) || !config::is_in_play(boma) {
        return;
    }
    let frame = VarModule::get_int(boma.object(), vars::common::instance::BREATHING_FRAME);
    // starts over when both waits have passed
    VarModule::set_int(boma.object(), vars::common::instance::BREATHING_FRAME, (frame + 1) % 60);
    let size = WorkModule::get_param_float(boma, hash40("effect_scale"), 0) / WIIFIT_EFFECT_SCALE;
    for (effect, joint, height, wait) in BREATHING_EFFECTS {
        if frame % wait == 0 {
            follow_effect(boma, effect, Hash40::new(joint), &Vector3f::new(0.0, height * size, 0.0), &Vector3f::zero(), size);
        }
    }
}
