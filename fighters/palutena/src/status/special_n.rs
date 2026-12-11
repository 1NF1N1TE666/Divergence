use super::*;
use globals::*;
use config::Special;

// claude code: Explosive Flame (Sm4sh custom N2). Ultimate made it Palutena's side special, so the neutral
// input plays the side special's own statuses whole (config::copy_status): Ultimate's scripts, motion,
// article and param_special_s, untouched
pub unsafe fn explosive_flame(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_N);
}

// the stick past this, the way she faces, is a flick
const FLICK_STICK: f32 = 0.8;

// opff: Explosive Flame's far version. Ultimate picks it from the side special's flick input, which a neutral
// input never has, so a flick forward during the startup (before the flame comes out on frame 22) asks for it
pub unsafe extern "C" fn flame_flick(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N
    || config::custom_number(boma, Special::Neutral) != 2
    || MotionModule::frame(boma) >= 21.0 {
        return;
    }
    if ControlModule::get_stick_x(boma) * PostureModule::lr(boma) >= FLICK_STICK {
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

const START: i32 = 20;
const HOLD_MIN: i32 = 18;
const HOLD_MAX: i32 = 180;
// Sm4sh's light is a wall of tall white beams around her. Ours is Pit's entry light recoloured white with pale
// blue and a few warm beams, looped, as PALUTENA_HEAVEN_LIGHT in her transplant bank (spread and height are set
// in the bank). Off in light_off, or by column_off when the status ends any other way.
// The hold's halo is Sm4sh's BackLight3, slowed to 0.25 so the 38-frame halo stays up through most of the hold.
// backlight2 (a flash spreading from her centre) and the start sound se_palutena_special_n03 (= Sm4sh N3_01, which
// Ult plays as Autoreticle's lock-on) are out
const COLUMN: &str = "palutena_heaven_light";
// the light boxes' rehit, read by acmd/specials.rs game_specialn3
pub const REHIT: i32 = 5;

#[derive(Clone, Copy, PartialEq)]
enum Phase { Start, Hold, End }

#[derive(Clone, Copy)]
struct Light { phase: Phase, timer: i32 }

static mut LIGHTS: [Light; 8] = [Light { phase: Phase::Start, timer: 0 }; 8];

// this fighter's Heavenly Light state
unsafe fn light(boma: *mut BattleObjectModuleAccessor) -> &'static mut Light {
    &mut LIGHTS[WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize]
}

// the phase's motion and ground handling for the situation. inherit: keep the frame (landing or walking off
// mid-move)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    let phase = light(boma).phase;
    let motion = match (phase, ground) {
        (Phase::Start, true) => "special_n3_start",
        (Phase::Hold, true) => "special_n3",
        (Phase::End, true) => "special_n3_end",
        (Phase::Start, false) => "special_air_n3_start",
        (Phase::Hold, false) => "special_air_n3",
        (Phase::End, false) => "special_air_n3_end"
    };
    GroundModule::correct(boma, GroundCorrectKind(if ground {*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK} else {*GROUND_CORRECT_KIND_AIR}));
    if inherit {
        KineticModule::change_kinetic(boma, if ground {*FIGHTER_KINETIC_TYPE_GROUND_STOP} else {*FIGHTER_KINETIC_TYPE_AIR_STOP});
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    } else {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    }
}

// light off: column and wand effects gone
unsafe fn light_off(fighter: &mut L2CFighterCommon) {
    for effect in [COLUMN, "palutena_wand_light1", "palutena_backlight", "palutena_backlight2"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
}

// status main: start phase, then the loop
unsafe extern "C" fn heavenly_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    *light(boma) = Light { phase: Phase::Start, timer: 0 };
    set_motion(fighter, false);
    ItemModule::set_have_item_visibility(boma, false, 0);
    macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light1"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    fighter.sub_shift_status_main(L2CValue::Ptr(heavenly_main_loop as *const () as _))
}

// status main loop: start, hold with the column, end
unsafe extern "C" fn heavenly_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let light = light(boma);
    if light.phase == Phase::End && MotionModule::is_end(boma) {
        let next = if fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND {FIGHTER_STATUS_KIND_WAIT} else {FIGHTER_STATUS_KIND_FALL};
        fighter.change_status(next.into(), false.into());
        return 0.into();
    }
    if !StatusModule::is_changing(boma) && StatusModule::situation_kind(boma) != StatusModule::prev_situation_kind(boma) {
        set_motion(fighter, true);
    }
    light.timer += 1;
    let t = light.timer;
    match light.phase {
        Phase::Start => {
            if t == 12 {
                macros::EFFECT_FOLLOW_ALPHA(fighter, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 22, -3, 0, 50, 0, 1, true, 0.6);
            }
            if t >= START {
                *light = Light { phase: Phase::Hold, timer: 0 };
                set_motion(fighter, false);
            }
        }
        Phase::Hold => {
            if t == 1 {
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
            if t >= HOLD_MAX || (t >= HOLD_MIN && !held) {
                *light = Light { phase: Phase::End, timer: 0 };
                set_motion(fighter, false);
                light_off(fighter);
                macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_appeal_twinkle"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 1, true);
                SoundModule::stop_status_se(boma);
            }
        }
        Phase::End => {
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
    if StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_N {
        EffectModule::kill_kind(boma, Hash40::new(COLUMN), false, false);
    }
}
