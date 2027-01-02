use super::*;
use globals::*;
use config::Special;

// claude code: Explosive Flame (Sm4sh custom N2). Ultimate made it Palutena's side special, so the neutral
// input plays the side special's own statuses whole (config::copy_status): Ultimate's scripts, motion,
// article and param_special_s, untouched
pub unsafe fn explosive_flame(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_N);
}

// opff: Explosive Flame's far version. Ultimate picks it from the side special's flick input, which a neutral
// input never has, so a flick forward during the startup (before the flame comes out on frame 22) asks for it
pub unsafe extern "C" fn flame_flick(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N
    || config::custom_number(boma, Special::Neutral) != 2
    || MotionModule::frame(boma) >= 21.0 {
        return;
    }
    if ControlModule::get_stick_x(boma) * PostureModule::lr(boma) >= VarModule::get_float(fighter.battle_object, vars::palutena::tuning::FLICK_STICK) {
        WorkModule::on_flag(boma, *FIGHTER_PALUTENA_STATUS_SPECIAL_S_FLAG_SMASH);
    }
}

// claude code: Heavenly Light (Sm4sh custom N3). Sm4sh ran it as three motions, ported from Sm4sh into romfs
// (special_n3_start 20 frames, the special_n3 loop 41 frames held for 18 to 180 frames by vl group 13 rows 12
// and 13, special_n3_end 53 frames; air versions too), each played at rate 1.0. Sm4sh's light boxes,
// effects and sounds run here by phase, since the hold length is the player's. Ultimate's pre, init
// (momentum: param_special_n row 2), exec and end stay
pub unsafe fn heavenly_light(fighter: &mut L2CFighterCommon) {
    config::custom_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_N, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, heavenly_main as *const ());
}

// Sm4sh's light is a wall of tall white beams around her. Ours is Pit's entry light recoloured white with pale
// blue and a few warm beams, looped, as PALUTENA_HEAVEN_LIGHT in her transplant bank (spread and height are set
// in the bank). Off as its status ends, or by column_off when the status ends any other way.
// The hold's halo is Sm4sh's BackLight3, slowed to 0.25 so the 38-frame halo stays up through most of the hold.
// backlight2 (a flash spreading from her centre) and the start sound se_palutena_special_n03 (= Sm4sh N3_01, which
// Ult plays as Autoreticle's lock-on) are out
const COLUMN: &str = "palutena_heaven_light";

// the move's phases
const PHASE_START: i32 = 0;
const PHASE_HOLD: i32 = 1;
const PHASE_END: i32 = 2;

// the phase's motion and ground handling for the situation. inherit: keep the frame (landing or walking off
// mid-move)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = grounded(fighter);
    let motion = match (phase(fighter), ground) {
        (PHASE_START, true) => "special_n3_start",
        (PHASE_HOLD, true) => "special_n3",
        (PHASE_END, true) => "special_n3_end",
        (PHASE_START, false) => "special_air_n3_start",
        (PHASE_HOLD, false) => "special_air_n3",
        _ => "special_air_n3_end"
    };
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK} else {*GROUND_CORRECT_KIND_AIR}));
    if inherit {
        KineticModule::change_kinetic(boma, if ground {*FIGHTER_KINETIC_TYPE_GROUND_STOP} else {*FIGHTER_KINETIC_TYPE_AIR_STOP});
    }
    play_motion(boma, motion, 1.0, inherit);
}

// status main: start phase, then the loop
unsafe extern "C" fn heavenly_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    set_phase(fighter, PHASE_START);
    set_motion(fighter, false);
    ItemModule::set_have_item_visibility(boma, false, 0);
    macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light1"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    fighter.sub_shift_status_main(L2CValue::Ptr(heavenly_main_loop as *const () as _))
}

// status main loop: start, hold with the column, end
unsafe extern "C" fn heavenly_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if phase(fighter) == PHASE_END && MotionModule::is_end(boma) {
        wait_or_fall(fighter);
        return 0.into();
    }
    if is_situation_changed(boma) {
        set_motion(fighter, true);
    }
    let t = count_frame(fighter);
    match phase(fighter) {
        PHASE_START => {
            if t == 12 {
                macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 22, -3, 0, 50, 0, 1, true, 0.6);
            }
            if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::SPECIAL_N_START) {
                set_phase(fighter, PHASE_HOLD);
                set_motion(fighter, false);
            }
        }
        PHASE_HOLD => {
            if t == 1 {
                VarModule::on_flag(fighter.battle_object, vars::palutena::instance::HEAVENLY_LIGHT_COLUMN);
                macros::EFFECT_FOLLOW(fighter, Hash40::new(COLUMN), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light1"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
                macros::PLAY_STATUS(fighter, Hash40::new("se_palutena_special_n3_hold"));
                super::super::sm4sh_voice(fighter, super::super::VOICE_N3);
                ControlModule::set_rumble(boma, Hash40::new("rbkind_nohitm"), 0, false, 0x50000000);
            }
            if t == 2 {
                macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 22, -3, 0, 50, 0, 1, true, 0.7);
                macros::LAST_EFFECT_SET_RATE(fighter, 0.25);
            }
            let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL);
            if t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::HOLD_MAX) || (t >= VarModule::get_int(fighter.battle_object, vars::palutena::tuning::HOLD_MIN) && !held) {
                set_phase(fighter, PHASE_END);
                set_motion(fighter, false);
                // light off: column and wand effects gone
                VarModule::off_flag(fighter.battle_object, vars::palutena::instance::HEAVENLY_LIGHT_COLUMN);
                for effect in [COLUMN, "palutena_wand_light1", "palutena_backlight", "palutena_backlight2"] {
                    macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
                }
                macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_appeal_twinkle"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 1, true);
                SoundModule::stop_status_se(boma);
            }
        }
        _ => {
            if t == 20 {
                macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_appeal_twinkle"), false, false);
            }
        }
    }
    0.into()
}

// opff: the looping column goes when the status ends without the end phase (hit, grabbed, ledge)
pub unsafe extern "C" fn column_off(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if VarModule::is_flag(fighter.battle_object, vars::palutena::instance::HEAVENLY_LIGHT_COLUMN) && StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N {
        VarModule::off_flag(fighter.battle_object, vars::palutena::instance::HEAVENLY_LIGHT_COLUMN);
        EffectModule::kill_kind(boma, Hash40::new(COLUMN), false, false);
    }
}
