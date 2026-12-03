use super::*;
use globals::*;
use config::Special;

// claude code: Explosive Flame (Sm4sh custom N2). Ultimate made it Palutena's side special, so the neutral
// input plays the side special's own statuses whole (config::copy_status): Ultimate's scripts, motion,
// article and param_special_s, untouched
pub unsafe fn explosive_flame(fighter: &mut L2CFighterCommon) {
    config::copy_status(fighter, Special::Neutral, *FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_N);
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
// Sm4sh's light (SSBWiki screenshot, PtcPalutenaHeavenslight) is tall golden streak columns standing around her, out
// to the edges of the r25 box. Stand-in (Grant's pick, 2026-12-02): palutena_pressure, her own up smash pillar of
// light, upright at scale 1 as in her up smash, vanilla colour (a gold tint came out wrong, Grant 2026-12-02), one per pillar spot at world positions (pillars()),
// respawned every PILLAR_EVERY frames of the hold, off in light_off. Round-shaped ef_common picks all read as circles
// in game: sys_level_up, sys_spirits_up, sys_status_all_up, sys_item_arrival, her entry pillars.
// The hold's halo is Sm4sh's BackLight3, slowed to 0.25 so the 38-frame halo stays up through most of the hold.
// backlight2 (a flash spreading from her centre) and the start sound se_palutena_special_n03 (= Sm4sh N3_01, which
// Ult plays as Autoreticle's lock-on) are out (Grant, 2026-12-02)
const PILLAR: &str = "palutena_pressure";
// The pillar's columns and flares live 28 frames from one burst, so a respawn every 20 pulsed. Now each pillar plays at
// PILLAR_RATE (56 frames) and a new one starts every half life at PILLAR_ALPHA, so two overlap and fade in and out
// against each other in place of one flashing.
const PILLAR_EVERY: i32 = 28;
const PILLAR_RATE: f32 = 0.5;
const PILLAR_ALPHA: f32 = 0.6;
const PILLARS: [(f32, f32); 4] = [(-11.0, 1.0), (11.0, 1.0), (-21.0, 1.0), (21.0, 1.0)];

#[derive(Clone, Copy, PartialEq)]
enum Phase { Start, Hold, End }

#[derive(Clone, Copy)]
struct Light { phase: Phase, timer: i32 }

static mut LIGHTS: [Light; 8] = [Light { phase: Phase::Start, timer: 0 }; 8];

unsafe fn light(boma: *mut BattleObjectModuleAccessor) -> &'static mut Light {
    &mut LIGHTS[WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize]
}

// the phase's motion and ground handling for the situation. inherit: keep the frame (landing or walking off
// mid-move)
unsafe fn set_motion(fighter: &mut L2CFighterCommon, inherit: bool) {
    let boma = fighter.module_accessor;
    let ground = fighter.global_table[SITUATION_KIND] == SITUATION_KIND_GROUND;
    let motion = match (light(boma).phase, ground) {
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

// Sm4sh's three light boxes (1% x Autoreticle's Ultimate damage ratio 3.5 / 2.9, kbg x 41 / 42, then kbg x1.5 for
// 50% more push, Grant 2026-12-02): no flinch, a set push, air and ground targets apart
unsafe fn light_boxes(fighter: &mut L2CFighterCommon) {
    macros::ATTACK(fighter, 0, 0, Hash40::new("top"), 1.2, 24, 147, 9, 0, 25.0, 0.0, 45.0, 0.0, Some(0.0), Some(23.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 5, false, true, true, false, false, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    macros::ATTACK(fighter, 1, 0, Hash40::new("top"), 1.2, 24, 147, 5, 0, 25.0, 0.0, 70.0, 0.0, Some(0.0), Some(15.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 5, false, true, true, false, false, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    macros::ATTACK(fighter, 2, 0, Hash40::new("top"), 1.2, 24, 147, 19, 0, 25.0, 0.0, 45.0, 0.0, Some(0.0), Some(23.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 5, false, true, true, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
}

// claude code: every pillar version spawned with EFFECT_FOLLOW on top plus an x offset showed at her centre in game
// (Grant, 5 rounds), so the pillars are placed at world spots instead: her position + x, on her feet
unsafe fn pillars(boma: *mut BattleObjectModuleAccessor) {
    let base = Vector3f { x: PostureModule::pos_x(boma), y: PostureModule::pos_y(boma), z: PostureModule::pos_z(boma) };
    let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    for (x, scale) in PILLARS {
        let pos = Vector3f { x: base.x + x, y: base.y, z: base.z };
        let handle = EffectModule::req(boma, Hash40::new(PILLAR), &pos, &rot, scale, 0, -1, false, 0) as u32;
        EffectModule::set_rate(boma, handle, PILLAR_RATE);
        EffectModule::set_alpha(boma, handle, PILLAR_ALPHA);
    }
}

unsafe fn light_off(fighter: &mut L2CFighterCommon) {
    for effect in [PILLAR, "palutena_wand_light1", "palutena_backlight", "palutena_backlight2"] {
        macros::EFFECT_OFF_KIND(fighter, Hash40::new(effect), false, false);
    }
}

unsafe extern "C" fn heavenly_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    *light(boma) = Light { phase: Phase::Start, timer: 0 };
    set_motion(fighter, false);
    ItemModule::set_have_item_visibility(boma, false, 0);
    macros::EFFECT_FOLLOW(fighter, Hash40::new("palutena_wand_light1"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    fighter.sub_shift_status_main(L2CValue::Ptr(heavenly_main_loop as *const () as _))
}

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
                light_boxes(fighter);
            }
        }
        Phase::Hold => {
            if t % PILLAR_EVERY == 1 {
                pillars(boma);
            }
            if t == 1 {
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
                AttackModule::clear_all(boma);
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
