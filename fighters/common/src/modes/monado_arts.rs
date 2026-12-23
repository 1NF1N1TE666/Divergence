use super::*;

// claude code: monado arts mode, Shulk's Monado Arts for everyone but Shulk (who keeps his
// own). shield + B, or the input config.toml gives (mode_inputs.rs), starts a pick, the way Shulk's B does: tap it for the next art, or hold it past
// circle_menu_frame for the wheel, point the stick at an art and let go of B. an art lasts active_time,
// its cooldown (unavailable_time) counts from the moment it starts, and an art on cooldown can't be
// picked. how Shulk does it is in the divergence skill's studies/monado-arts.md: every number below is
// his (fighter/shulk/param/vl.prc, param_special_n row 0), and what each art changes is what his
// native art start (main 0x116b880) changes:
// - the four numbered multiplier slots (AttackModule power 5th, reaction 3rd; DamageModule damage 2nd,
//   reaction 4th). Shulk owns them, so they stack on everything else
// - the fighter's own movement params, through the param hook (function_hooks/get_param.rs, monado_param),
//   with jump speeds worked out again from the new heights and gravity
// Shulk's up-B height (Jump art) only his up-B reads, so here it's an upward push in SPECIAL_HI
// an art can be permanent too, Shulk's included, with or without this mode on (is_perma_art)
unsafe fn is_monado_on() -> bool {
    config::modes().monado_arts.is_some() && !is_results_screen()
}

const ART_COUNT: usize = 5;
const ART_NAMES: [&str; ART_COUNT] = ["jump", "speed", "shield", "buster", "smash"];
// param_special_n row 0, in seconds
const ACTIVE_TIME: [f32; ART_COUNT] = [6.0, 8.0, 6.0, 10.0, 8.0];
const UNAVAILABLE_TIME: [f32; ART_COUNT] = [18.0, 16.0, 18.0, 14.0, 16.0];
const CIRCLE_MENU_FRAME: i32 = 10;
const CIRCLE_MENU_STICK_VALUE: f32 = 0.6;
// the art colours, vl.prc list 0x1e8ee78282 (one RGB per art)
const ART_COLOR: [(f32, f32, f32); ART_COUNT] = [(0.1, 1.0, 0.1), (0.0, 0.62, 1.0), (1.0, 0.9, 0.0), (0.4, 0.0, 1.0), (1.0, 0.0, 0.0)];

const JUMP: usize = 0;
const SPEED: usize = 1;
const SHIELD: usize = 2;
const BUSTER: usize = 3;
const SMASH: usize = 4;

// the slots at art start: (power 5th, reaction 3rd, damage 2nd, reaction 4th). Jump: jump_damage_mul;
// Speed: spd_attack_power_mul; Shield: shield_attack_power_mul, shield_blow_mul, shield_damage_mul,
// shield_blown_mul; Buster: buster_attack_power_mul, buster_blow_mul, buster_damage_mul; Smash:
// smash_attack_power_mul, smash_blow_mul, smash_blown_mul
const ART_SLOTS: [Slots; ART_COUNT] = [
    Slots { power: 1.0, reaction: 1.0, damage: 1.3, blown: 1.0 },
    Slots { power: 0.7, reaction: 1.0, damage: 1.0, blown: 1.0 },
    Slots { power: 0.5, reaction: 0.8, damage: 0.5, blown: 0.6 },
    Slots { power: 1.4, reaction: 0.65, damage: 1.3, blown: 1.0 },
    Slots { power: 0.3, reaction: 1.25, damage: 1.0, blown: 1.2 },
];

// the fighter params each art multiplies, from the override lists Jump, Speed and Shield pass to main
// 0x75d8f0. heights (jump_y, mini_jump_y, jump_aerial_y) are their *_height_mul, and the jump speeds
// follow from them in the param hook
const ART_PARAMS: [&[(u64, f32)]; ART_COUNT] = [
    &[
        (hash40("jump_y"), 2.0), (hash40("mini_jump_y"), 2.0), (hash40("jump_aerial_y"), 2.0), // jump_height_mul
        (hash40("air_speed_x_stable"), 1.7), // jump_air_speed_x_mul
        (hash40("air_accel_y"), 1.4), // jump_air_speed_y_mul
        (hash40("air_speed_y_stable"), 1.4), (hash40("dive_speed_y"), 1.4), // jump_air_speed_y_max_mul
        (hash40("fly_speed_y_mul"), 2.0), // jump_fly_speed_y_mul
    ],
    &[
        (hash40("walk_speed_max"), 1.7), (hash40("walk_accel_mul"), 1.7), // spd_walk_speed_mul
        (hash40("dash_speed"), 2.0), // spd_dash_speed_mul
        (hash40("run_speed_max"), 2.0), (hash40("run_accel_mul"), 2.0), // spd_run_speed_mul
        (hash40("ground_brake"), 2.0), // spd_ground_brake_mul
        (hash40("air_speed_x_stable"), 1.4), (hash40("air_accel_x_mul"), 1.4), // spd_air_speed_x_mul
        (hash40("air_accel_y"), 1.2), // spd_air_speed_y_mul
        (hash40("jump_y"), 0.7), (hash40("mini_jump_y"), 0.7), (hash40("jump_aerial_y"), 0.7), // spd_height_mul
        (hash40("fly_speed_y_mul"), 0.7), // spd_fly_speed_y_mul
    ],
    &[
        (hash40("walk_speed_max"), 0.6), (hash40("walk_accel_mul"), 0.6), // shield_walk_speed_mul
        (hash40("dash_speed"), 0.7), // shield_dash_speed_mul
        (hash40("run_speed_max"), 0.6), (hash40("run_accel_mul"), 0.6), // shield_run_speed_mul
        (hash40("air_speed_x_stable"), 0.6), (hash40("air_accel_x_mul"), 0.6), // shield_air_speed_x_mul
        (hash40("jump_y"), 0.8), (hash40("mini_jump_y"), 0.8), (hash40("jump_aerial_y"), 0.8), // shield_height_mul
        (hash40("fly_speed_y_mul"), 0.7), // shield_fly_speed_y_mul
    ],
    &[],
    &[],
];
// Shield's shield_endure_mul and shield_endure_regen_mul, on the common shield size and regen
const SHIELD_ENDURE_MUL: f32 = 2.0;
const SHIELD_ENDURE_REGEN_MUL: f32 = 2.0;
// Jump's jump_special_hi_height_mul
const SPECIAL_HI_HEIGHT_MUL: f32 = 1.5;

// the art glow: the aura on Shulk's body, his shulk_monadarts_<art>_ef sets added to the common bank as sys_monadarts_<art>_ef
const GLOW_EFFECT: [&str; ART_COUNT] = ["sys_monadarts_jump_ef", "sys_monadarts_speed_ef", "sys_monadarts_shield_ef", "sys_monadarts_buster_ef", "sys_monadarts_smash_ef"];
// Buster's for fighters with no sword in hand: Smash's round aura in Buster's colours, since Buster's own is a line made for a blade
const BUSTER_BODY_EFFECT: &str = "sys_monadarts_buster_body_ef";
const HUD_LAYOUT: &str = "ui/layout/hud/monado/layout.arc";
// Shulk's sounds, added to the common bank (se_common): the wheel's per-art sound when the pick moves to
// an art (main 0x11651e0, table 0x71044709e0), and the one each art starts with (main 0x116b880, se_shulk_special_n03_01 to 05)
const PICK_SOUND: [&str; ART_COUNT] = ["se_common_monado_jump", "se_common_monado_speed", "se_common_monado_shield", "se_common_monado_buster", "se_common_monado_smash"];
const START_SOUND: [&str; ART_COUNT] = ["se_common_monado_end", "se_common_monado_start_speed", "se_common_monado_start_shield", "se_common_monado_start_buster", "se_common_monado_start_smash"];
// the wheel opening, and the first tap of a scroll (se_shulk_special_n01 in 0x11651e0)
const OPEN_SOUND: &str = "se_common_monado_open";
// the sound an art running out plays (main 0x116a420 with 1, the timeout branch of the tick 0x11651e0:
// se_shulk_special_N05, 0x14113cd927), added to se_common the same way
const TIMEOUT_SOUND: &str = "se_common_monado_timeout";
// what Shulk's timeout shows (0x116a420): shulk_monadarts_cancel on top, offset (0, 18, -4)
const CANCEL_EFFECT: &str = "sys_monadarts_cancel";
const TOP_OFFSET: (f32, f32, f32) = (0.0, 18.0, -4.0);

// the wheel (studies/monado-arts.md "Wheel"): Shulk's ef_shulk sets, added to the common bank as sys_*.
// one symbol per art round the fighter (grey _impossible while on cooldown), a centre on bust, and the
// pointed art's own effect on top
const WHEEL_CENTER: &str = "sys_monadarts_center";
const WHEEL_SECTOR: [&str; ART_COUNT] = ["sys_monadarts_jump", "sys_monadarts_speed", "sys_monadarts_shield", "sys_monadarts_buster", "sys_monadarts_smash"];
const WHEEL_SYMBOL: [&str; ART_COUNT] = ["sys_monadarts_jump_symbol", "sys_monadarts_speed_symbol", "sys_monadarts_shield_symbol", "sys_monadarts_buster_symbol", "sys_monadarts_smash_symbol"];
const WHEEL_IMPOSSIBLE: [&str; ART_COUNT] = ["sys_monadarts_jump_impossible", "sys_monadarts_speed_impossible", "sys_monadarts_shield_impossible", "sys_monadarts_buster_impossible", "sys_monadarts_smash_impossible"];
// circle_menu_zoom_frame: the wheel opens out over this many frames
const WHEEL_ZOOM_FRAME: i32 = 8;
// the cooldown gauge under an art's wheel symbol while it's on cooldown (main 0x116acb0 spawns it, 0x1169600 fills it,
// 0x116d930 places it): shulk_monadarts_gauge, never ending, tinted with the art's colour (vl.prc list 0x1e8ee78282,
// probably the table 0x116acb0 reads)
const WHEEL_GAUGE: &str = "sys_monadarts_gauge";
// what Shulk's symbol spawn (main 0x116b490, 0x116b330 for _impossible) does right after req: EffectModule
// vtable +0x360 with the symbol's kind and 20.0, then set_alpha. +0x360 is set_offset_to_camera_flat by
// kind (unexported; +0x368 is the same by handle, +0x370 the last effect's, which the ACMD command
// LAST_EFFECT_SET_OFFSET_TO_CAMERA_FLAT calls): it draws the symbols 20 units toward the camera, so they
// sit in front of the fighter. alpha: the pointed art 1.0, the others 0x2c77cb82dc (0.8), _impossible ones
// 0x2ee50a33d4 (0.55), all from vl.prc param_special_n
const WHEEL_CAMERA_OFFSET: f32 = 20.0;
const WHEEL_ALPHA_OTHER: f32 = 0.8;
const WHEEL_ALPHA_IMPOSSIBLE: f32 = 0.55;
// symbol spots (main 0x1168dd0), x the fighter's scale: x = spot.0 * zoom, y = 13 + spot.1 * zoom, from
// the fighter's position. the pointed art's symbol is full size (zoom), the others half
const WHEEL_SPOT: [(f32, f32); ART_COUNT] = [(-13.0, 2.0), (-10.0, -10.0), (10.0, -10.0), (13.0, 2.0), (0.0, 12.0)];
const WHEEL_HEIGHT: f32 = 13.0;
// the pointed art's effect on top: Shulk's tick (main 0x11651e0) spawns it, then EffectModule vtable +0x360
// (set_offset_to_camera_flat by kind) with -3.0
const WHEEL_TOP_CAMERA_OFFSET: f32 = -3.0;
// the pointed art's effect over its symbol: a little nearer the camera than the symbols (WHEEL_CAMERA_OFFSET)
const WHEEL_POINTED_CAMERA_OFFSET: f32 = 22.0;
// how Shulk's wheel stays up (main 0x11651e0, the per-frame loop while the wheel is open). every wheel set
// is a one-shot (its emitters end after 10-60 frames), so the tick holds each one still by writing its
// EffectManager entry: +0x260 is the effect's time scale (the field EffectModule::set_slow_rate_mul,
// vtable +0x378, writes for every effect a fighter owns) and +0x2d2 its stop flag (EffectModule vtable
// +0x1c0 sets it on every effect of an object, and clears it). counted from each effect's spawn:
// - a symbol: frame 0 scale 44 (its first update jumps 44 frames in), frame 1 on scale 0.00001, from
//   frame 2 the stop flag too
// - an _impossible symbol: scale 0.00001 once the pointed art's effect is past frame 44 and the art's
//   symbol counter past 10
// - the pointed art's effect on top: plays its first 44 frames, then scale 0.00001
const WHEEL_SYMBOL_SKIP: f32 = 44.0;
const WHEEL_HOLD_RATE: f32 = 0.00001;
const WHEEL_HOLD_FRAME: i32 = 44;
// the art effect's ending frame (0x2d in Shulk's decide branch)
const WHEEL_FINISH_FRAME: i32 = 45;
const WHEEL_IMPOSSIBLE_HOLD_FRAME: i32 = 10;

// lib::Singleton<lib::EffectManager>::instance_, exported by main (linked like collision.rs's
// BattleObjectSlow)
extern "C" {
    #[link_name = "_ZN3lib9SingletonINS_13EffectManagerEE9instance_E"]
    static EFFECT_MANAGER: *mut u8;
}

// a live effect's EffectManager entry, found the way Shulk's tick finds it: entry (handle >> 24), 0x300
// bytes each, whose +4 holds the same handle and whose byte +0x2d7 is 0 (Ghidra's `*instance_`: the
// singleton's value is the manager, and its first field is the entry table)
unsafe fn effect_entry(handle: u32) -> Option<*mut u8> {
    let manager = EFFECT_MANAGER;
    if (handle as i32) <= 0 || manager.is_null() {
        return None;
    }
    let table = *(manager as *const *mut u8);
    if table.is_null() {
        return None;
    }
    let entry = table.add((handle >> 24) as usize * 0x300);
    if *(entry.add(4) as *const u32) != handle || *entry.add(0x2d7) != 0 {
        return None;
    }
    Some(entry)
}

// the effect's time scale (EffectManager entry +0x260)
unsafe fn set_effect_time_scale(handle: u32, scale: f32) {
    if let Some(entry) = effect_entry(handle) {
        *(entry.add(0x260) as *mut f32) = scale;
    }
}

// the effect's stop flag (EffectManager entry +0x2d2)
unsafe fn set_effect_stop(handle: u32, stop: bool) {
    if let Some(entry) = effect_entry(handle) {
        *entry.add(0x2d2) = stop as u8;
    }
}

// claude code: keeps the HUD clear of the gauges on the fighter's card, at the nearest height with room (src/hud_gauges.rs reads
// them as they are this frame). it only moves once it has been in the way a while, so a flash or a flare doesn't shake it, and
// later still when somewhere nearer its own place opens up
unsafe fn raise_hud(boma: &mut BattleObjectModuleAccessor) {
    const COVERED_FRAMES: i32 = 15;
    const NEARER_FRAMES: i32 = 60;
    const SPEED: f32 = 4.0;
    let object = boma.object();
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let mut goal = VarModule::get_float(object, vars::common::instance::MONADO_RAISE_GOAL);
    let manager = function_hooks::fighter_manager() as usize;
    let Some((best, is_free)) = crate::hud_gauges::arts_height(manager, entry as usize, goal) else { return };
    let mut frames = VarModule::get_int(object, vars::common::instance::MONADO_RAISE_FRAME);
    frames = if !is_free {
        frames.max(0) + 1
    } else if best.abs() < goal.abs() - 1.0 {
        frames.min(0) - 1
    } else {
        0
    };
    if frames >= COVERED_FRAMES || frames <= -NEARER_FRAMES {
        frames = 0;
        goal = best;
        VarModule::set_float(object, vars::common::instance::MONADO_RAISE_GOAL, goal);
    }
    VarModule::set_int(object, vars::common::instance::MONADO_RAISE_FRAME, frames);

    let now = VarModule::get_float(object, vars::common::instance::MONADO_RAISE);
    if now != goal {
        set_hud_height(boma, now + (goal - now).clamp(-SPEED, SPEED));
    }
}

// puts the HUD this many card units up from its own place, by the frame of anim raise: frame 0 is the lowest it goes, and each
// frame is one unit up (studies/monado-hud.md, build.py RAISE_RANGE)
unsafe fn set_hud_height(boma: &mut BattleObjectModuleAccessor, height: f32) {
    VarModule::set_float(boma.object(), vars::common::instance::MONADO_RAISE, height);
    monado_hud(boma, dionysus_api::HudAction::Frame("raise", height - crate::hud_gauges::ARTS_LOWEST));
}

// fighters who have the mode: everyone but Shulk, while it's on
unsafe fn is_monado_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_monado_on() && boma.is_fighter() && boma.kind() != *FIGHTER_KIND_SHULK
}

// the input that starts a pick for this fighter, None when they don't have the mode or have no art left to pick (mode_inputs.rs)
pub unsafe fn monado_input(boma: &mut BattleObjectModuleAccessor) -> Option<mode_input::ModeInput> {
    if is_monado_fighter(boma) && !has_every_perma_art(boma) { config::modes().monado_arts } else { None }
}

// claude code: permanent arts, by the perma_<art> and perma_all modes for everyone, or Shulk's edits of the same names. they use
// the mode's multipliers for Shulk too, since his own code holds one art at a time, and work with monado_arts off. an art
// picked as well stacks on top. a permanent one can't be picked, from Shulk's own menu either (fighters/shulk/src/hooks.rs)
pub unsafe fn is_perma_art(boma: &mut BattleObjectModuleAccessor, art: usize) -> bool {
    boma.is_fighter() && (
        (config::modes().perma_arts[art] && !is_results_screen())
        || (boma.kind() == *FIGHTER_KIND_SHULK && (config::has_edit(boma, config::PERMA_ARTS[art]) || config::has_edit(boma, "perma_all")))
    )
}

// a quick no for a fighter no art of this file can be on for
unsafe fn can_have_arts(boma: &mut BattleObjectModuleAccessor) -> bool {
    let modes = config::modes();
    boma.is_fighter() && (
        modes.perma_arts.contains(&true)
        || if boma.kind() == *FIGHTER_KIND_SHULK { !config::config().edit_slots.is_empty() } else { modes.monado_arts.is_some() }
    )
}

// the art picked from the mode's menu, while it's on. never Shulk's
unsafe fn menu_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    if is_monado_fighter(boma) { active_art(boma) } else { None }
}

// the art Shulk picked himself, while it's on
unsafe fn shulk_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    if boma.kind() != *FIGHTER_KIND_SHULK || !boma.is_flag(*FIGHTER_SHULK_INSTANCE_WORK_ID_FLAG_SPECIAL_N_ACTIVE) {
        return None;
    }
    Some(boma.get_int(*FIGHTER_SHULK_INSTANCE_WORK_ID_INT_SPECIAL_N_TYPE) as usize)
}

// how many times this file applies an art: once if it's permanent or picked from the menu. what Shulk picks himself, his own
// code applies
unsafe fn art_stacks(boma: &mut BattleObjectModuleAccessor, art: usize) -> i32 {
    is_perma_art(boma, art) as i32 + (menu_art(boma) == Some(art)) as i32
}

// true when any art is permanent on this fighter
pub unsafe fn has_perma_art(boma: &mut BattleObjectModuleAccessor) -> bool {
    can_have_arts(boma) && (0..ART_COUNT).any(|art| is_perma_art(boma, art))
}

// true when all five arts are permanent on this fighter, so there's nothing left to pick
pub unsafe fn has_every_perma_art(boma: &mut BattleObjectModuleAccessor) -> bool {
    can_have_arts(boma) && (0..ART_COUNT).all(|art| is_perma_art(boma, art))
}

// the first art after this one, going round, that isn't permanent
pub unsafe fn next_free_art(boma: &mut BattleObjectModuleAccessor, art: usize) -> Option<usize> {
    (1..=ART_COUNT)
        .map(|step| (art + step) % ART_COUNT)
        .find(|art| !is_perma_art(boma, *art))
}

// the multiplier slots of every art on, multiplied together, the one Shulk picked himself too (fighter_slots, mod.rs)
pub unsafe fn art_slots(boma: &mut BattleObjectModuleAccessor) -> Slots {
    let mut slots = Slots::NONE;
    if !can_have_arts(boma) {
        return slots;
    }
    let shulk_art = shulk_art(boma);
    for (art, mul) in ART_SLOTS.iter().enumerate() {
        for _ in 0..art_stacks(boma, art) + (shulk_art == Some(art)) as i32 {
            slots = slots.stack(*mul);
        }
    }
    slots
}

// every frame, every fighter (opff.rs), after monado_fighter_frame: Jump's up-B, and the permanent arts' glows. slots_frame
// (mod.rs) sets their multipliers
pub unsafe extern "C" fn perma_arts_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !can_have_arts(boma) {
        return;
    }
    let is_shulk = boma.kind() == *FIGHTER_KIND_SHULK;
    if !is_shulk {
        special_hi_height(boma);
    }
    if !has_perma_art(boma) {
        return;
    }
    // reads the model now, as the match starts, not when the glows do
    model::body_model(boma);
    if is_shulk && is_perma_art(boma, JUMP) {
        boma.set_float(SPECIAL_HI_HEIGHT_MUL, *FIGHTER_SHULK_INSTANCE_WORK_ID_FLOAT_SPECIAL_HI_HEIGHT_MUL);
    }
    let is_in_play = config::is_in_play(boma);
    for art in 0..ART_COUNT {
        if !is_perma_art(boma, art) {
            continue;
        }
        if is_in_play {
            keep_glow(boma, art);
        } else if menu_art(boma) != Some(art) {
            glow_handles(art).iter().for_each(|id| kill_kept(boma, *id));
        }
    }
}

// the art active now, if any
unsafe fn active_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    let art = VarModule::get_int(boma.object(), vars::common::instance::MONADO_ART);
    if art > 0 { Some(art as usize - 1) } else { None }
}

// frames left on art `art`'s cooldown
unsafe fn cooldown(boma: &mut BattleObjectModuleAccessor, art: usize) -> i32 {
    VarModule::get_int(boma.object(), vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32)
}

// true when the menu can pick the art: not on cooldown, not permanent
unsafe fn can_pick(boma: &mut BattleObjectModuleAccessor, art: usize) -> bool {
    cooldown(boma, art) == 0 && !is_perma_art(boma, art)
}

// the param hook's question (function_hooks/get_param.rs): this fighter param times every art that's on
pub unsafe fn monado_param(boma: &mut BattleObjectModuleAccessor, param_type: u64, value: f32) -> f32 {
    if !can_have_arts(boma) {
        return value;
    }
    let mut value = value;
    for (art, params) in ART_PARAMS.iter().enumerate() {
        if let Some((_, mul)) = params.iter().find(|(hash, _)| *hash == param_type) {
            value *= mul.powi(art_stacks(boma, art));
        }
    }
    value
}

// whether an art that's on changes jump heights or gravity, so the jump speeds need working out again
pub unsafe fn monado_rebuilds_jumps(boma: &mut BattleObjectModuleAccessor) -> bool {
    can_have_arts(boma) && [JUMP, SPEED, SHIELD].iter().any(|art| art_stacks(boma, *art) > 0)
}

// the common shield params under Shield: shield_max (its size) and shield_recovery1 (its regen)
pub unsafe fn monado_common_param(boma: &mut BattleObjectModuleAccessor, param_hash: u64, value: f32) -> f32 {
    const SHIELD_MAX: u64 = hash40("shield_max");
    const SHIELD_REGEN: u64 = hash40("shield_recovery1");
    let mul = match param_hash {
        SHIELD_MAX => SHIELD_ENDURE_MUL,
        SHIELD_REGEN => SHIELD_ENDURE_REGEN_MUL,
        _ => return value
    };
    if can_have_arts(boma) { value * mul.powi(art_stacks(boma, SHIELD)) } else { value }
}

// the player's HUD card (studies/monado-hud.md). a missing Dionysus or layout only logs
unsafe fn monado_hud(boma: &mut BattleObjectModuleAccessor, action: dionysus_api::HudAction) {
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as u32;
    let _ = dionysus_api::hud_entry(entry, &action);
}

// the icon shows art `art`, the last one picked as the old icon sliding out, coloured if it can be
// picked and grey if it can't
unsafe fn hud_show_art(boma: &mut BattleObjectModuleAccessor, art: usize) {
    use dionysus_api::HudAction::*;
    let last = VarModule::get_int(boma.object(), vars::common::instance::MONADO_LAST);
    for (index, name) in ART_NAMES.iter().enumerate() {
        monado_hud(boma, Show(&format!("art_{}", name), index == art));
        monado_hud(boma, Show(&format!("old_{}", name), last > 0 && index == last as usize - 1));
    }
    if !VarModule::is_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN) {
        VarModule::on_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN);
        monado_hud(boma, Play("mode_all_in"));
    }
    monado_hud(boma, Play("mode_change"));
    let state = if can_pick(boma, art) { "select" } else { "empty" };
    monado_hud(boma, Play(&format!("mode_{}_{:02}", state, art)));
}

// slides the HUD icon out, once
unsafe fn hud_hide_art(boma: &mut BattleObjectModuleAccessor) {
    if VarModule::is_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN) {
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN);
        monado_hud(boma, dionysus_api::HudAction::Play("mode_all_out"));
    }
}

// the game's own effect size for each fighter (fighter_param's effect_scale), next to Shulk's, since the glows
// are made for his body
const SHULK_EFFECT_SCALE: f32 = 1.05;
unsafe fn glow_size(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let scale = WorkModule::get_param_float(boma, hash40("effect_scale"), 0);
    if scale > 0.0 { scale / SHULK_EFFECT_SCALE } else { 1.0 }
}

// what Aura multiplies the arts' body effects by, the same as the aura on the hands. 1.0 without aura mode, or for Lucario
unsafe fn glow_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if aura::is_aura_on() && aura::is_aura_fighter(boma) { aura::aura_effect_size(aura::fighter_aura(boma)) } else { 1.0 }
}

// the part each art's glow goes on, as on Shulk (main 0x116cf10 on): feet, torso, sword (hands without one, buster_blades), hands
const GLOW_PART: [i32; ART_COUNT] = [model::BODY_FEET, model::BODY_FEET, model::BODY_WAIST, model::BODY_HANDS, model::BODY_HANDS];

// the work ints of an art's glow handles, one per bone
fn glow_handles(art: usize) -> [i32; 2] {
    let first = vars::common::instance::MONADO_GLOW_JUMP + art as i32 * 2;
    [first, first + 1]
}

// kills every picked art's glow and clears the handles. a permanent art's stays (perma_arts_frame)
unsafe fn kill_glow(boma: &mut BattleObjectModuleAccessor) {
    for art in 0..ART_COUNT {
        if !is_perma_art(boma, art) {
            glow_handles(art).iter().for_each(|id| kill_kept(boma, *id));
        }
    }
}

// an effect on a bone: its name, the bone, and where from there
type Glow = (&'static str, u64, Vector3f, Vector3f, f32);

// claude code: Buster's fire on a sword. it's made for the Monado: its emitters sit 5 to 8 units up +X from the bone, in a line
// along it. so it starts at the grip, turned (degrees, Z after Y) the way the blade points and sized to it
unsafe fn blade_glow(blade: &model::Blade) -> Glow {
    const FIRE_MIDDLE: f32 = 7.0;
    let length = blade.length();
    let [x, y, z] = [0, 1, 2].map(|axis| (blade.end[axis] - blade.start[axis]) / length);
    let rot = Vector3f::new(0.0, -z.clamp(-1.0, 1.0).asin().to_degrees(), y.atan2(x).to_degrees());
    let [start_x, start_y, start_z] = blade.start;
    (GLOW_EFFECT[BUSTER], blade.bone, Vector3f::new(start_x, start_y, start_z), rot, length / 2.0 / FIRE_MIDDLE)
}

// claude code: Buster's fire on the weapons the model shows now, one or a pair. none = the hands get it. when they change (a sword
// put on the back, another weapon out), the fire on the old ones goes first
unsafe fn buster_blades(boma: &mut BattleObjectModuleAccessor) -> [Option<Glow>; 2] {
    let blades = model::shown_blades(boma);
    let object = boma.object();
    // a blade is read once and never moves, so its address tells it from the rest
    let places = blades.map(|blade| blade.map_or(0, |blade| blade as *const model::Blade as usize as i32));
    let ids = [vars::common::instance::MONADO_BLADE, vars::common::instance::MONADO_BLADE_PAIR];
    if ids.map(|id| VarModule::get_int(object, id)) != places {
        ids.iter().zip(places).for_each(|(id, place)| VarModule::set_int(object, *id, place));
        glow_handles(BUSTER).iter().for_each(|id| kill_kept(boma, *id));
    }
    blades.map(|blade| blade.map(|blade| blade_glow(blade)))
}

// the art's glow on each of its bones
unsafe fn keep_glow(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let mut glows = if art == BUSTER { buster_blades(boma) } else { [None, None] };
    if glows[0].is_none() {
        let effect = if art == BUSTER { BUSTER_BODY_EFFECT } else { GLOW_EFFECT[art] };
        let (joints, pos) = model::body_spot(boma, GLOW_PART[art]);
        let size = glow_size(boma);
        glows = joints.map(|joint| if joint != 0 { Some((effect, joint, pos, Vector3f::zero(), size)) } else { None });
    }
    let aura = glow_aura(boma);
    for (id, glow) in glow_handles(art).iter().copied().zip(glows) {
        let Some((effect, joint, pos, rot, size)) = glow else { continue };
        let size = size * aura;
        let handle = keep_effect(boma, id, effect, Hash40::new_raw(joint), &pos, &rot, size);
        // Aura changes while the art is on
        if handle != 0 && aura::is_aura_on() {
            EffectModule::set_scale(boma, handle, &Vector3f::new(size, size, size));
        }
    }
}

// Shulk's activation flash (effect_specialn<art>): sys_equip_end on both feet, scale 0.4, the art's colour
unsafe fn start_flash(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let (r, g, b) = ART_COLOR[art];
    let size = 0.4 * glow_size(boma) * glow_aura(boma);
    let (joints, pos) = model::body_spot(boma, model::BODY_FEET);
    for joint in joints.iter().copied().filter(|joint| *joint != 0) {
        let handle = follow_effect(boma, "sys_equip_end", Hash40::new_raw(joint), &pos, &Vector3f::zero(), size);
        if handle != 0 {
            EffectModule::set_rgb(boma, handle, r, g, b);
        }
    }
}

// art start (main 0x116b880): the cooldown starts now, the last art's changes go, the new art's come in
unsafe fn start_art(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let object = boma.object();
    VarModule::set_int(object, vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32, (UNAVAILABLE_TIME[art] * 60.0) as i32);
    kill_glow(boma);
    VarModule::set_int(object, vars::common::instance::MONADO_ART, art as i32 + 1);
    VarModule::set_int(object, vars::common::instance::MONADO_ACTIVE_FRAME, (ACTIVE_TIME[art] * 60.0) as i32);
    VarModule::set_int(object, vars::common::instance::MONADO_LAST, art as i32 + 1);
    VarModule::set_int(object, vars::common::instance::MONADO_FLASH_TIER, 0);
    ART_SLOTS[art].set(boma);
    start_flash(boma, art);
    play_sound(boma, START_SOUND[art]);
    keep_glow(boma, art);
    use dionysus_api::HudAction::*;
    monado_hud(boma, Play(&format!("mode_decide_{:02}", art)));
    monado_hud(boma, Play(&format!("mode_select_{:02}", art)));
    monado_hud(boma, Play("gauge_all_in"));
    monado_hud(boma, Frame(&format!("guage_{:02}", art), 100.0));
}

// an effect at a world spot, rotation 0
unsafe fn effect_at(boma: &mut BattleObjectModuleAccessor, effect: &str, pos: &Vector3f, scale: f32) -> u32 {
    EffectModule::req(boma, Hash40::new(effect), pos, &Vector3f::zero(), scale, 0, -1, false, 0) as u32
}

// an effect following the fighter's top bone at TOP_OFFSET
unsafe fn effect_on_top(boma: &mut BattleObjectModuleAccessor, effect: &str) -> u32 {
    let (x, y, z) = TOP_OFFSET;
    follow_effect(boma, effect, Hash40::new("top"), &Vector3f::new(x, y, z), &Vector3f::zero(), 1.0)
}

// the wheel, each frame it's open (main 0x1168dd0 / 0x116d930): it opens out over circle_menu_zoom_frame, with a centre on
// the fighter, each art's symbol and gauge round them, and the pointed art's effect on its symbol
unsafe fn wheel_tick(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    VarModule::inc_int(object, vars::common::instance::MONADO_WHEEL_FRAME);
    let open = VarModule::get_int(object, vars::common::instance::MONADO_WHEEL_FRAME);
    let zoom = open.min(WHEEL_ZOOM_FRAME) as f32 / WHEEL_ZOOM_FRAME as f32;
    let size = PostureModule::scale(boma);
    keep_effect(boma, vars::common::instance::MONADO_CENTER_EFFECT, WHEEL_CENTER, Hash40::new("bust"), &Vector3f::zero(), &Vector3f::zero(), 1.0);
    let pointed = VarModule::get_int(object, vars::common::instance::MONADO_SELECT) - 1;
    // frames since the pointed art's effect was spawned (Shulk's work int 0x100000d0), counted every frame the wheel is open
    VarModule::inc_int(object, vars::common::instance::MONADO_SECTOR_FRAME);
    if pointed >= 0 {
        let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
        if sector == 0 || !EffectModule::is_exist_effect(boma, sector) {
            wheel_point(boma, pointed as usize);
        } else if VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME) > WHEEL_HOLD_FRAME {
            set_effect_time_scale(sector, WHEEL_HOLD_RATE);
        }
    }
    for art in 0..ART_COUNT {
        let is_pointed = art as i32 == pointed;
        let (spot_x, spot_y) = WHEEL_SPOT[art];
        let pos = Vector3f::new(
            PostureModule::pos_x(boma) + spot_x * zoom * size,
            PostureModule::pos_y(boma) + (WHEEL_HEIGHT + spot_y * zoom) * size,
            PostureModule::pos_z(boma),
        );
        let scale = if is_pointed { zoom } else { zoom * 0.5 } * size;
        wheel_symbol(boma, art, is_pointed, &pos, scale);
        if is_pointed {
            let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
            if sector != 0 {
                EffectModule::set_pos(boma, sector, &pos);
                EffectModule::set_scale(boma, sector, &Vector3f::new(scale, scale, 1.0));
            }
        }
        wheel_gauge(boma, art, &pos, scale, zoom, open);
    }
}

// an art's symbol, each frame the wheel is open: grey if it can't be picked, and held still (WHEEL_SYMBOL_SKIP and the rest above)
unsafe fn wheel_symbol(boma: &mut BattleObjectModuleAccessor, art: usize, is_pointed: bool, pos: &Vector3f, scale: f32) {
    let object = boma.object();
    let id = vars::common::instance::MONADO_SYMBOL_JUMP + art as i32;
    let frame_id = vars::common::instance::MONADO_SYMBOL_FRAME_JUMP + art as i32;
    // the symbol changes kind when the art can be picked again, or no more: an _impossible handle is kept negative
    let ready = can_pick(boma, art);
    let kept = VarModule::get_int(object, id);
    let mut handle = kept.unsigned_abs();
    if kept != 0 && (kept > 0) != ready {
        EffectModule::kill(boma, handle, false, false);
        handle = 0;
    }
    if handle == 0 || !EffectModule::is_exist_effect(boma, handle) {
        let effect = if ready { WHEEL_SYMBOL[art] } else { WHEEL_IMPOSSIBLE[art] };
        handle = effect_at(boma, effect, pos, scale);
        offset_to_camera(boma, effect, WHEEL_CAMERA_OFFSET);
        VarModule::set_int(object, id, if ready { handle as i32 } else { -(handle as i32) });
        // Shulk zeroes the art's counter when he spawns its symbol (main 0x116b490), not its _impossible
        if ready {
            // -1: the new effect's own setup runs after this frame's writes, so a skip written on the spawn frame is lost
            VarModule::set_int(object, frame_id, -1);
        }
    }
    let frame = VarModule::get_int(object, frame_id);
    VarModule::set_int(object, frame_id, frame + 1);
    if handle == 0 {
        return;
    }
    EffectModule::set_alpha(boma, handle, if is_pointed { 1.0 } else if ready { WHEEL_ALPHA_OTHER } else { WHEEL_ALPHA_IMPOSSIBLE });
    EffectModule::set_pos(boma, handle, pos);
    EffectModule::set_scale(boma, handle, &Vector3f::new(scale, scale, 1.0));
    if ready {
        if frame == 0 {
            set_effect_time_scale(handle, WHEEL_SYMBOL_SKIP);
        } else if frame > 0 {
            set_effect_time_scale(handle, WHEEL_HOLD_RATE);
        }
        if frame > 1 {
            set_effect_stop(handle, true);
        }
    } else if frame > WHEEL_IMPOSSIBLE_HOLD_FRAME
    && VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME) > WHEEL_HOLD_FRAME {
        set_effect_time_scale(handle, WHEEL_HOLD_RATE);
    }
}

// an art's cooldown gauge, each frame the wheel is open. Shulk spawns it once the wheel is past frame 2,
// camera offset 20 like the symbols, hidden until placed; it sits under the symbol at the symbol's scale
// (y - 5 x scale - 2.5 x zoom) and fills through texture 1's UV offset (-fill, 0), fill = 1 - cooldown
// left / cooldown. it goes when the cooldown ends
unsafe fn wheel_gauge(boma: &mut BattleObjectModuleAccessor, art: usize, pos: &Vector3f, scale: f32, zoom: f32, open: i32) {
    let object = boma.object();
    let id = vars::common::instance::MONADO_GAUGE_JUMP + art as i32;
    let left = cooldown(boma, art);
    let mut gauge = VarModule::get_int(object, id) as u32;
    if left == 0 {
        if gauge != 0 {
            EffectModule::kill(boma, gauge, false, false);
            VarModule::set_int(object, id, 0);
        }
        return;
    }
    if gauge == 0 || !EffectModule::is_exist_effect(boma, gauge) {
        if open <= 2 {
            return;
        }
        gauge = EffectModule::req(boma, Hash40::new(WHEEL_GAUGE), &Vector3f::zero(), &Vector3f::zero(), 1.0, 0, -1, false, 0) as u32;
        VarModule::set_int(object, id, gauge as i32);
        if gauge == 0 {
            return;
        }
        offset_to_camera(boma, WHEEL_GAUGE, WHEEL_CAMERA_OFFSET);
        let (r, g, b) = ART_COLOR[art];
        EffectModule::set_rgb(boma, gauge, r, g, b);
        EffectModule::set_visible(boma, gauge, false);
    }
    EffectModule::set_scale(boma, gauge, &Vector3f::new(scale, scale, 1.0));
    EffectModule::set_pos(boma, gauge, &Vector3f::new(pos.x, pos.y - 5.0 * scale - 2.5 * zoom, pos.z));
    EffectModule::set_custom_uv_offset(boma, gauge, &Vector2f::new(-1.0, 0.0), 0);
    EffectModule::set_visible(boma, gauge, true);
    let total = (UNAVAILABLE_TIME[art] * 60.0).max(1.0);
    let fill = 1.0 - left as f32 / total;
    EffectModule::set_custom_uv_offset(boma, gauge, &Vector2f::new(0.0, 0.0), 0);
    EffectModule::set_custom_uv_offset(boma, gauge, &Vector2f::new(-fill, 0.0), 1);
}

// EffectModule vtable +0x360 (set_offset_to_camera_flat by kind, see WHEEL_CAMERA_OFFSET): every effect of
// that kind this fighter owns draws `offset` units toward the camera (field +0x278 of each effect)
unsafe fn offset_to_camera(boma: &mut BattleObjectModuleAccessor, effect: &str, offset: f32) {
    let module = *((boma as *mut BattleObjectModuleAccessor as *const u8).add(0x140) as *const *mut u64);
    if module.is_null() {
        return;
    }
    let vtable = *module as *const usize;
    let set: extern "C" fn(*mut u64, u64, f32) = std::mem::transmute(*vtable.add(0x360 / 8));
    set(module, hash40(effect), offset);
}

// the stick moved the wheel to art `art`: its own effect on top (main 0x11651e0, the 0x100000ce handle)
unsafe fn wheel_point(boma: &mut BattleObjectModuleAccessor, art: usize) {
    // the pointed art's effect on top (Shulk's 0x100000ce, top (0, 18, -4)) is the wheel's highlight: the
    // big outlined art at its own wheel spot, over the symbols
    kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
    let effect = if can_pick(boma, art) { WHEEL_SECTOR[art] } else { WHEEL_IMPOSSIBLE[art] };
    // placed on the pointed symbol each frame by wheel_tick: it sits over the pointed art on the wheel, not over the head
    let handle = EffectModule::req(boma, Hash40::new(effect), &Vector3f::zero(), &Vector3f::zero(), 1.0, 0, -1, false, 0) as u32;
    offset_to_camera(boma, effect, WHEEL_POINTED_CAMERA_OFFSET);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_SECTOR_EFFECT, handle as i32);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_SECTOR_FRAME, 0);
}

// kills every wheel effect: center, pointed art, symbols and gauges
unsafe fn wheel_close(boma: &mut BattleObjectModuleAccessor) {
    kill_kept(boma, vars::common::instance::MONADO_CENTER_EFFECT);
    kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
    for art in 0..ART_COUNT {
        let id = vars::common::instance::MONADO_SYMBOL_JUMP + art as i32;
        let kept = VarModule::get_int(boma.object(), id);
        if kept != 0 {
            EffectModule::kill(boma, kept.unsigned_abs(), false, false);
            VarModule::set_int(boma.object(), id, 0);
        }
        kill_kept(boma, vars::common::instance::MONADO_GAUGE_JUMP + art as i32);
    }
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_WHEEL_FRAME, 0);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_SECTOR_FRAME, 0);
}

// art end, by time running out (timeout: Shulk's end sound and cancel effect) or a KO / reset:
// everything back to 1.0 and the glow gone
unsafe fn end_art(boma: &mut BattleObjectModuleAccessor, timeout: bool) {
    if active_art(boma).is_none() {
        return;
    }
    if timeout {
        play_sound(boma, TIMEOUT_SOUND);
        effect_on_top(boma, CANCEL_EFFECT);
    }
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_ART, 0);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_ACTIVE_FRAME, 0);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_FLASH_TIER, 0);
    Slots::NONE.set(boma);
    kill_glow(boma);
    monado_hud(boma, dionysus_api::HudAction::Play("gauge_all_out"));
    hud_hide_art(boma);
}

// a tap: its sound and the next art's effect on top now, the art itself (and the HUD) only once no
// other tap comes for neutral_frame (Shulk's param_special_n, 30)
unsafe fn tap_scroll(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let Some(art) = next_art(boma) else { return };
    let is_first = VarModule::get_int(object, vars::common::instance::MONADO_PENDING) == 0;
    play_sound(boma, if is_first { OPEN_SOUND } else { PICK_SOUND[art] });
    kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
    let handle = effect_on_top(boma, WHEEL_SECTOR[art]);
    offset_to_camera(boma, WHEEL_SECTOR[art], WHEEL_TOP_CAMERA_OFFSET);
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_EFFECT, handle as i32);
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_FRAME, 0);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING, art as i32 + 1);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING_FRAME, TAP_WAIT_FRAME);
}

// Shulk's neutral_frame: a tapped art starts this long after the last tap
const TAP_WAIT_FRAME: i32 = 30;

// the art decided (wheel let go, or a tap's wait over): Shulk's flag 0x200000e7 branch in 0x11651e0 sets the
// art effect's time scale to 45 - its age for one update, so it jumps to its ending at once, stop flag off;
// the next frame (flag 0x200000e8) puts it back to 1.0 (finish_tick)
unsafe fn finish_art_effect(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
    if sector == 0 {
        return;
    }
    let skip = WHEEL_FINISH_FRAME - VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME);
    set_effect_time_scale(sector, skip.max(1) as f32);
    set_effect_stop(sector, false);
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_EFFECT, 0);
    VarModule::set_int(object, vars::common::instance::MONADO_FINISH_EFFECT, sector as i32);
}

// the frame after finish_art_effect: the art effect back to time scale 1.0
unsafe fn finish_tick(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let finish = VarModule::get_int(object, vars::common::instance::MONADO_FINISH_EFFECT) as u32;
    if finish != 0 {
        set_effect_time_scale(finish, 1.0);
        VarModule::set_int(object, vars::common::instance::MONADO_FINISH_EFFECT, 0);
    }
}

// a tapped art waiting out TAP_WAIT_FRAME: it starts (HUD icon included) when the wait runs out
unsafe fn pending_tick(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let pending = VarModule::get_int(object, vars::common::instance::MONADO_PENDING);
    if pending == 0 || VarModule::is_flag(object, vars::common::instance::MONADO_MENU) {
        return;
    }
    let left = VarModule::get_int(object, vars::common::instance::MONADO_PENDING_FRAME) - 1;
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING_FRAME, left);
    let age = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME) + 1;
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_FRAME, age);
    if left > 0 {
        return;
    }
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING, 0);
    finish_art_effect(boma);
    let art = pending as usize - 1;
    if can_pick(boma, art) {
        hud_show_art(boma, art);
        start_art(boma, art);
    }
}

// the next art a tap picks: the one after the one waiting (or the last picked), passing over the
// ones that can't be picked
unsafe fn next_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    let pending = VarModule::get_int(boma.object(), vars::common::instance::MONADO_PENDING);
    let last = if pending > 0 { pending } else { VarModule::get_int(boma.object(), vars::common::instance::MONADO_LAST) };
    (1..=ART_COUNT)
        .map(|step| (last as usize + step - 1) % ART_COUNT)
        .find(|art| can_pick(boma, *art))
}

// the wheel's sectors (main 0x11651e0), by the stick's angle in degrees: jump from 125 round to -160,
// speed -160 to -90, shield -90 to -20, buster -20 to 55, smash 55 to 125. one that can't be picked is none
unsafe fn wheel_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    let (x, y) = (boma.stick_x(), boma.stick_y());
    if (x * x + y * y).sqrt() < CIRCLE_MENU_STICK_VALUE {
        return None;
    }
    let angle = y.atan2(x).to_degrees();
    let art = match angle {
        a if (-160.0..-90.0).contains(&a) => SPEED,
        a if (-90.0..-20.0).contains(&a) => SHIELD,
        a if (-20.0..55.0).contains(&a) => BUSTER,
        a if (55.0..125.0).contains(&a) => SMASH,
        _ => JUMP
    };
    if can_pick(boma, art) { Some(art) } else { None }
}

// closes an open pick: menu and wheel flags off, moves given back, wheel gone
unsafe fn close_menu(boma: &mut BattleObjectModuleAccessor) {
    if VarModule::is_flag(boma.object(), vars::common::instance::MONADO_MENU) {
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_MENU);
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_WHEEL);
    }
    mode_inputs::close(boma);
    wheel_close(boma);
}

// the pick: the mode's input starts it (mode_inputs.rs), from any status, and lasts while all its buttons are
// held. any of them let go ("B let go" below) before circle_menu_frame is a tap; held longer, the wheel opens
// and letting go starts the art the stick points at
unsafe fn monado_menu(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::MONADO_MENU) {
        // the input opens it from any status, hitstun included
        if !mode_inputs::is_open(boma) {
            return;
        }
        VarModule::on_flag(object, vars::common::instance::MONADO_MENU);
        VarModule::set_int(object, vars::common::instance::MONADO_MENU_FRAME, 0);
        VarModule::set_int(object, vars::common::instance::MONADO_SELECT, 0);
        return;
    }
    if mode_inputs::is_held(boma) {
        let frame = VarModule::get_int(object, vars::common::instance::MONADO_MENU_FRAME) + 1;
        VarModule::set_int(object, vars::common::instance::MONADO_MENU_FRAME, frame);
        if frame < CIRCLE_MENU_FRAME {
            return;
        }
        if !VarModule::is_flag(object, vars::common::instance::MONADO_WHEEL) {
            VarModule::on_flag(object, vars::common::instance::MONADO_WHEEL);
            play_sound(boma, OPEN_SOUND);
            VarModule::set_int(object, vars::common::instance::MONADO_PENDING, 0);
            kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
        }
        let select = wheel_art(boma).map_or(0, |art| art as i32 + 1);
        if select != VarModule::get_int(object, vars::common::instance::MONADO_SELECT) {
            VarModule::set_int(object, vars::common::instance::MONADO_SELECT, select);
            if select == 0 {
                // stick back in the middle: nothing pointed, the art effect on top goes
                kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
            } else {
                // the wheel alone shows the pointed art: the HUD icon only changes once B is let go
                play_sound(boma, PICK_SOUND[select as usize - 1]);
                wheel_point(boma, select as usize - 1);
            }
        }
        wheel_tick(boma);
        return;
    }
    if !VarModule::is_flag(object, vars::common::instance::MONADO_WHEEL) {
        // a tap (B let go before the wheel opened) scrolls; Shulk goes straight to the wheel on a hold, so
        // nothing shows on the press
        VarModule::off_flag(object, vars::common::instance::MONADO_MENU);
        mode_inputs::close(boma);
        tap_scroll(boma);
        return;
    }
    // the pointed art's effect, held still while the wheel was open, plays on to its end (Shulk's release
    // branch, flag 0x200000e8: time scale 1.0, stop flag off); the rest of the wheel goes
    finish_art_effect(boma);
    close_menu(boma);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING, 0);
    let select = VarModule::get_int(object, vars::common::instance::MONADO_SELECT);
    if select > 0 {
        hud_show_art(boma, select as usize - 1);
        start_art(boma, select as usize - 1);
    } else if active_art(boma).is_none() {
        hud_hide_art(boma);
    }
}

// Jump's up-B height: upward speed in SPECIAL_HI gets the extra half on top
unsafe fn special_hi_height(boma: &mut BattleObjectModuleAccessor) {
    if !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_HI) || StopModule::is_stop(boma) {
        return;
    }
    let stacks = art_stacks(boma, JUMP);
    if stacks == 0 {
        return;
    }
    let (_, motion_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
    let (_, stop_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    let (_, gravity_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    let y = motion_y + stop_y + gravity_y;
    if y > 0.0 {
        let push = Vector3f::new(0.0, y * (SPECIAL_HI_HEIGHT_MUL.powi(stacks) - 1.0), 0.0);
        KineticModule::add_speed_outside(boma, *KINETIC_OUTSIDE_ENERGY_TYPE_WIND_NO_ADDITION, &push);
    }
}

// the art's time left on the gauge, and the icon blinking faster through its last five seconds
unsafe fn hud_tick(boma: &mut BattleObjectModuleAccessor, art: usize, left: i32) {
    use dionysus_api::HudAction::*;
    let total = ACTIVE_TIME[art] * 60.0;
    monado_hud(boma, Frame(&format!("guage_{:02}", art), 100.0 * left as f32 / total));
    let seconds = (left as f32 / 60.0).ceil() as i32;
    let tier = if seconds <= 5 { (5 - seconds).clamp(0, 4) + 1 } else { 0 };
    if tier != 0 && tier != VarModule::get_int(boma.object(), vars::common::instance::MONADO_FLASH_TIER) {
        VarModule::set_int(boma.object(), vars::common::instance::MONADO_FLASH_TIER, tier);
        monado_hud(boma, Play(&format!("mode_flashing_{:02}", tier - 1)));
    }
}

// a fighter starting a match, or a training-mode reset (L+R+A, the menu's reset): no art, no
// cooldowns, no pick, nothing on screen, the HUD part on.
// on_start runs once a match; a training reset runs the fighter's init again (the vtable on_init
// Training Modpack hooks), so this sits on both
unsafe extern "C" fn monado_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_monado_fighter(boma) {
        return;
    }
    monado_reset(boma);
}

// no art, no cooldowns, no pick, HUD cleared
unsafe fn monado_reset(boma: &mut BattleObjectModuleAccessor) {
    use dionysus_api::HudAction::*;
    close_menu(boma);
    end_art(boma, false);
    kill_glow(boma);
    Slots::NONE.set(boma);
    hud_hide_art(boma);
    monado_hud(boma, Play("gauge_all_off"));
    let object = boma.object();
    for id in [vars::common::instance::MONADO_ART, vars::common::instance::MONADO_ACTIVE_FRAME, vars::common::instance::MONADO_LAST,
               vars::common::instance::MONADO_FLASH_TIER, vars::common::instance::MONADO_SELECT,
               vars::common::instance::MONADO_PENDING, vars::common::instance::MONADO_PENDING_FRAME] {
        VarModule::set_int(object, id, 0);
    }
    for art in 0..ART_COUNT {
        VarModule::set_int(object, vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32, 0);
    }
    // the HUD part goes on at the fighter's first frame (hud_setup): at on_start the entry id and costume
    // slot aren't set yet (both read 0), so every fighter's HUD call landed on player 1's card
    VarModule::off_flag(object, vars::common::instance::MONADO_HUD_SET);
}

// the HUD part on, cleared, and down at its own place, once per reset
unsafe fn hud_setup(boma: &mut BattleObjectModuleAccessor) {
    use dionysus_api::HudAction::*;
    if VarModule::is_flag(boma.object(), vars::common::instance::MONADO_HUD_SET) {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::MONADO_HUD_SET);
    monado_hud(boma, Play("mode_all_out"));
    monado_hud(boma, Play("gauge_all_off"));
    monado_hud(boma, Show("monado", true));
    VarModule::set_float(boma.object(), vars::common::instance::MONADO_RAISE_GOAL, 0.0);
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_RAISE_FRAME, 0);
    set_hud_height(boma, 0.0);
}

// every frame, every fighter (opff.rs): cooldowns and the active art count down, the pick runs, the glow
// stays up. a KO ends the art and the pick
pub unsafe extern "C" fn monado_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_monado_fighter(boma) {
        return;
    }
    hud_setup(boma);
    raise_hud(boma);
    // reads the model now, as the match starts, not when the first art does
    model::body_model(boma);
    let object = boma.object();
    for art in 0..ART_COUNT {
        VarModule::countdown_int(object, vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32, 0);
    }
    if is_out(boma) {
        close_menu(boma);
        VarModule::set_int(object, vars::common::instance::MONADO_PENDING, 0);
        end_art(boma, false);
        hud_hide_art(boma);
        return;
    }
    finish_tick(boma);
    monado_menu(boma);
    pending_tick(boma);
    let Some(art) = active_art(boma) else { return };
    let left = VarModule::get_int(object, vars::common::instance::MONADO_ACTIVE_FRAME) - 1;
    if left <= 0 {
        end_art(boma, true);
        return;
    }
    VarModule::set_int(object, vars::common::instance::MONADO_ACTIVE_FRAME, left);
    keep_glow(boma, art);
    hud_tick(boma, art, left);
}

// the HUD layout goes on every card, once, if config.toml lists the mode at all (it can't be taken off again).
// its root part starts hidden and only Show("monado", true) brings it up, so Shulk's card and matches with
// the mode off stay clear
pub fn monado_hud_layout() {
    static ADDED: std::sync::Once = std::sync::Once::new();
    if !config::config().mode_listed("monado_arts") {
        return;
    }
    ADDED.call_once(|| {
        if let Err(error) = dionysus_api::hud_layout_every(HUD_LAYOUT) {
            println!("[divergence] monado arts HUD layout not registered: {:?}", error);
        }
    });
}

// at boot, when the common nro loads (Dionysus is up by then)
fn monado_nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        monado_hud_layout();
    }
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(monado_fighter_start)
        .on_init(monado_fighter_start)
        .install();
    skyline::nro::add_hook(monado_nro_hook);
    crate::hud_gauges::install();
}
