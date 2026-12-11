// Yoshi's per-frame code: the Egg Roll customs.

use super::*;
use globals::*;
use config::Special;

// claude code: Heavy Egg Roll (side B custom 2) has super armor while rolling, like Sm4sh's loop script
// (2A25155D(1,0)). Armor goes on in SPECIAL_S_LOOP and comes off on the first frame of whatever follows it.
unsafe fn heavy_roll_armor(boma: *mut BattleObjectModuleAccessor) {
    if config::custom_number(boma, Special::Side) != 2 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_LOOP {
        DamageModule::set_no_reaction_mode_status(boma, DamageNoReactionMode { _address: *DAMAGE_NO_REACTION_MODE_ALWAYS as u8 }, -1.0, -1.0, -1);
    } else if StatusModule::prev_status_kind(boma, 0) == *FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_LOOP && (*boma).status_frame() == 0 {
        DamageModule::reset_no_reaction_mode_status(boma);
    }
}

// claude code: Sm4sh's custom egg looks follow the rolling egg (SSBWiki portraits), from Yoshi's transplant bank:
// Heavy's pink spikes and glow, Light's blue rays and glow. The bursts are short, so they respawn every 8 loop frames.
// Light also leaves a thin blue ring where the egg was every 5 frames.
unsafe fn roll_looks(boma: *mut BattleObjectModuleAccessor) {
    let custom = config::custom_number(boma, Special::Side);
    if custom == 1
    || StatusModule::status_kind(boma) != *FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_LOOP {
        return;
    }
    let frame = (*boma).status_frame();
    if frame % 8 == 0 {
        let eff = if custom == 2 {"yoshi_roll_heavy"} else {"yoshi_roll_light"};
        EffectModule::req_follow(boma, Hash40::new(eff), Hash40::new("egg"), &Vector3f::zero(), &Vector3f::zero(), 1.0, false, 0, 0, 0, 0, 0, false, false);
    }
    if custom == 3 && frame % 5 == 0 {
        let mut pos = Vector3f::zero();
        ModelModule::joint_global_position(boma, Hash40::new("egg"), &mut pos, false);
        EffectModule::req(boma, Hash40::new("yoshi_roll_ring"), &pos, &Vector3f::zero(), 1.0, 0, -1, false, 0);
    }
}

// claude code: Light Egg Roll (side B custom 3) always ends when Yoshi lands (SSBWiki: "Always ends on landing").
unsafe fn light_roll_landing(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Side) != 3
    || StatusModule::status_kind(boma) != *FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_LOOP
    || !StatusModule::is_situation_changed(boma)
    || StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND {
        return;
    }
    fighter.change_status(FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_END.into(), false.into());
}

// claude code: Light Egg Roll launch speed. Sm4sh's loop script adds x+3 on its first frame (F1FBEFEE(3,0)).
// The loop always starts airborne (the start hop), and the loop helper carries sum speed through CONTROL (air) or
// STOP (ground) each frame, so the add goes on that energy once, y untouched, capped like Sm4sh (air 3.3, ground 1.47).
unsafe fn light_roll_launch(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Side) != 3
    || StatusModule::status_kind(boma) != *FIGHTER_YOSHI_STATUS_KIND_SPECIAL_S_LOOP
    || (*boma).status_frame() != 0 {
        return;
    }
    let lr = PostureModule::lr(boma);
    let vx = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).abs();
    let (energy, cap) = if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        (*FIGHTER_KINETIC_ENERGY_ID_STOP, 1.47)
    } else {
        (*FIGHTER_KINETIC_ENERGY_ID_CONTROL, 3.3)
    };
    let x = (vx + 3.0).min(cap) * lr;
    fighter.clear_lua_stack();
    lua_args!(fighter, energy, x, 0.0);
    app::sv_kinetic_energy::set_speed(fighter.lua_state_agent);
}

// runs the Egg Roll custom checks each frame
unsafe extern "C" fn yoshi_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    heavy_roll_armor(boma);
    roll_looks(boma);
    light_roll_launch(fighter);
    light_roll_landing(fighter);
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.on_line(Main, yoshi_frame);
}
