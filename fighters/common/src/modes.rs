// claude code: modes, roster-wide systems a player turns on in config.toml ([modes], src/config.rs), picked
// again as each match loads (match_setup_hook_divergence). everything here is always installed.
// aura first, then monado arts, then witch time, then crit; the hooks they need call in here, and every call checks the mode's
// switch first, so with a mode off the game runs as if it weren't there
use super::*;

// claude code: aura mode, Lucario's Aura for everyone. every fighter but Lucario (who keeps
// his own, Force Palm and Extreme Speed formulas included) gets an Aura multiplier worked out the way the
// game works out his: from their percent, times Stock Aura from the stock standings, held between 0.6x
// and 1.8x. it multiplies:
// - damage: every hitbox they and their projectiles put out (ATTACK and ATTACK_ABS, function_hooks/attack.rs)
//   and any power a status sets on a hitbox afterwards (AttackModule::set_power), which is how counters
//   and charged projectiles get theirs. knockback follows the damage, like Lucario's
// - projectile size: a weapon's scale, the first time it puts out a hitbox (so props that never attack,
//   like bows, keep their size), and every scale it sets itself after that (charge shots growing).
//   hitboxes grow with the scale, like Aura Sphere's. summons and held weapons that attack (Luma, Pikmin,
//   Wario's bike, Arsene, whips) keep their size (NOT_PROJECTILES), their hits still get the damage
// - mobility of moves: how far attacks and specials carry them (move_farther). falling, drift and plain
//   movement (walks, dashes, Kazuya's crouch dash, Peach's float) are left alone
// a weapon takes its owner's Aura the first time it's needed and keeps it. items don't get any.
// the formula's numbers are Lucario's own (fighter/lucario/param/vl.prc, param_aurapower), read off
// the vanilla file, since other fighters can't read his params. Stamina's HP formula isn't done: stamina
// matches use the percent one with their damage taken
unsafe fn is_aura_on() -> bool {
    config::modes().aura
}

// param_aurapower: 0.66x at 0%, 1x at 65%, 1.67x at 190%, straight lines between, flat past the ends
const MIN_AURAPOWER: f32 = 0.66;

const MAX_AURAPOWER: f32 = 1.67;
const BASIS_DAMAGE: f32 = 65.0;
const MAX_DAMAGE: f32 = 190.0;

// Stock Aura, 4+ players at rank +2 / -2 (handi_max / handi_min). per rank and per half-player-count
// that's 0.085 off when ahead and 0.2 on when behind
const HANDI_MAX: f32 = 0.66;

const HANDI_MIN: f32 = 1.8;

// the whole multiplier's floor and cap
const BOTTOM: f32 = 0.6;

const CAP: f32 = 1.8;

// Stock Aura eases to a new value over 375 frames per half-player-count (750 at 4+ players)
const STOCK_EASE_FRAMES: f32 = 375.0;

// param_aurascale: the hand effects' size, 0.4 at 0.6x Aura up to 1.2 at 1.35x
const MIN_SCALE: f32 = 0.4;

const MIN_SCALE_AURA: f32 = 0.6;
const MAX_SCALE: f32 = 1.2;
const MAX_SCALE_AURA: f32 = 1.35;

// Lucario's own hand aura: his P_LucarioHadou emitter set, added to the common bank as
// SYS_LUCARIO_HADOU (romfs/effect/system/common/ef_common.eff, set 199) so every fighter has it loaded.
// a transplant into the system effects didn't load. if it never spawns (req_follow gives 0, e.g. another
// mod's ef_common wins), the common effect closest to it, sys_final_aura2, is used instead
const AURA_EFFECT: &str = "sys_lucario_hadou";
const AURA_EFFECT_FALLBACK: &str = "sys_final_aura2";

// weapons that attack but aren't projectiles: summons and held weapons keep their size
const NOT_PROJECTILES: [i32; 6] = [0xE6, 0x9D, 0x8A, 0x1EC, 0x1AD, 0x1BE]; // ROSETTA_TICO, PIKMIN_PIKMIN, WARIO_WARIOBIKE, JACK_DOYLE, SIMON_WHIP, RICHTER_WHIP

// the percent half of the multiplier
fn percent_aura(percent: f32) -> f32 {
    let percent = percent.clamp(0.0, MAX_DAMAGE);
    if percent <= BASIS_DAMAGE {
        1.0 + (percent - BASIS_DAMAGE) * (1.0 - MIN_AURAPOWER) / BASIS_DAMAGE
    } else {
        1.0 + (percent - BASIS_DAMAGE) * (MAX_AURAPOWER - 1.0) / (MAX_DAMAGE - BASIS_DAMAGE)
    }
}

// fighters who get the mode: everyone but Lucario, who has the real thing
unsafe fn is_aura_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && boma.kind() != *FIGHTER_KIND_LUCARIO
}

// Stock Aura's target, and how many frames it eases over. like the game: only humans count (a CPU gets
// none, and CPUs aren't counted against), rank is how many stocks they're ahead of last place plus how
// many they're behind first place, held to -2..2. time and coin matches have no stocks to compare, so
// they get none here
unsafe fn stock_target(boma: &mut BattleObjectModuleAccessor) -> (f32, f32) {
    let none = (1.0, STOCK_EASE_FRAMES);
    let manager = function_hooks::fighter_manager();
    if manager.is_null() || function_hooks::is_cpu(boma) {
        return none;
    }
    let own_entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let own_info = lua_bind::FighterManager::get_fighter_information(manager, FighterEntryID(own_entry));
    if own_info.is_null() {
        return none;
    }
    let own = lua_bind::FighterInformation::stock_count(own_info) as i32;
    let mut players = 1;
    let mut most = i32::MIN;
    let mut fewest = i32::MAX;
    for entry in 0..8 {
        if entry == own_entry || lua_bind::FighterManager::get_fighter_entry(manager, FighterEntryID(entry)) == 0 {
            continue;
        }
        let info = lua_bind::FighterManager::get_fighter_information(manager, FighterEntryID(entry));
        if info.is_null() || lua_bind::FighterInformation::is_operation_cpu(info) {
            continue;
        }
        let stocks = lua_bind::FighterInformation::stock_count(info) as i32;
        players += 1;
        most = most.max(stocks);
        fewest = fewest.min(stocks);
    }
    if players < 2 {
        return none;
    }
    let rank = ((own - fewest).max(0) + (own - most).min(0)).clamp(-2, 2) as f32;
    let half_players = players.min(4) as f32 / 2.0;
    let target = if rank > 0.0 {
        1.0 - (1.0 - HANDI_MAX) / 4.0 * rank * half_players
    } else {
        1.0 - (HANDI_MIN - 1.0) / 4.0 * rank * half_players
    };
    (target, STOCK_EASE_FRAMES * half_players)
}

// eases the Stock Aura multiplier toward the standings' target, like the game does
unsafe fn update_stock_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let object = boma.object();
    let mut current = VarModule::get_float(object, vars::common::instance::AURA_STOCK_MUL);
    if current == 0.0 || boma.is_status(*FIGHTER_STATUS_KIND_ENTRY) {
        current = 1.0;
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_TARGET, 1.0);
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_STEP, 0.0);
    }
    let (target, frames) = stock_target(boma);
    if (target - VarModule::get_float(object, vars::common::instance::AURA_STOCK_TARGET)).abs() > 0.0001 {
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_TARGET, target);
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_STEP, (target - current).abs() / frames);
    }
    let step = VarModule::get_float(object, vars::common::instance::AURA_STOCK_STEP);
    current = if current < target { (current + step).min(target) } else { (current - step).max(target) };
    VarModule::set_float(object, vars::common::instance::AURA_STOCK_MUL, current);
    current
}

// a fighter's Aura right now (1.0 with the mode off, or for Lucario)
pub unsafe fn fighter_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if !is_aura_on() || !is_aura_fighter(boma) {
        return 1.0;
    }
    let aura = VarModule::get_float(boma.object(), vars::common::instance::AURA_POWER);
    if aura > 0.0 { aura } else { percent_aura(DamageModule::damage(boma, 0)) }
}

// the fighter a weapon belongs to (the founder, past any weapons that made it), if it's an aura fighter
unsafe fn weapon_owner(boma: &mut BattleObjectModuleAccessor) -> Option<&'static mut BattleObjectModuleAccessor> {
    let id = boma.get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32;
    if !sv_battle_object::is_active(id) || sv_battle_object::category(id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return None;
    }
    let owner = &mut *sv_battle_object::module_accessor(id);
    if is_aura_fighter(owner) { Some(owner) } else { None }
}

// a weapon's Aura, its owner's the first time it's asked for. not when it spawns: it doesn't know its owner
// yet there (the ID reads 0, which is player 1), so everyone's weapons took player 1's
unsafe fn weapon_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if !VarModule::has_var_module(boma.object()) {
        return 1.0;
    }
    let aura = VarModule::get_float(boma.object(), vars::common::instance::AURA_POWER);
    if aura > 0.0 {
        return aura;
    }
    match weapon_owner(boma) {
        Some(owner) => {
            let aura = fighter_aura(owner);
            VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, aura);
            aura
        }
        None => 1.0
    }
}

// what a hitbox's damage gets multiplied by (attack.rs)
pub unsafe fn power_mul(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if !is_aura_on() {
        return 1.0;
    }
    if boma.is_fighter() {
        fighter_aura(boma)
    } else if boma.is_weapon() {
        weapon_aura(boma)
    } else {
        1.0
    }
}

// true for a weapon whose size takes its owner's Aura (not a summon or held weapon)
unsafe fn is_projectile(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_aura_on() && boma.is_weapon() && !NOT_PROJECTILES.contains(&boma.kind())
    && VarModule::has_var_module(boma.object())
}

// called as a weapon puts out a hitbox (attack.rs): the first time, its size takes its Aura. the scale
// is set back to itself, and the set_scale hook (below, scale_mul) does the multiplying
pub unsafe fn scale_projectile(boma: &mut BattleObjectModuleAccessor) {
    if !is_projectile(boma)
    || VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED)
    || weapon_aura(boma) == 1.0 {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
    PostureModule::set_scale(boma, PostureModule::scale(boma), false);
}

// what a scale a weapon sets gets multiplied by, once its size has taken its Aura
pub unsafe fn scale_mul(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if !is_projectile(boma) || !VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED) {
        return 1.0;
    }
    weapon_aura(boma)
}

// the attacks every fighter shares
unsafe fn is_common_attack(status_kind: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_ATTACK,
        *FIGHTER_STATUS_KIND_ATTACK_100,
        *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3,
        *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4_START,
        *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD,
        *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_START,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD,
        *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_START,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD,
        *FIGHTER_STATUS_KIND_ATTACK_LW4,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ].contains(&status_kind)
}

// true while they're in an attack or a special. common statuses: the attacks above. the four specials.
// a fighter's own statuses (SPECIAL_N and up) count when they follow on from a move (AURA_IN_MOVE,
// carried from status to status by fighter_frame), or once they put out a hitbox (Ryu's command
// normals, Kazuya's moves out of crouch dash). crouch dash itself, Peach's float and the like follow
// on from plain movement and never attack, so they don't count
unsafe fn is_in_move(boma: &mut BattleObjectModuleAccessor) -> bool {
    let status_kind = boma.status();
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return is_common_attack(status_kind);
    }
    [
        *FIGHTER_STATUS_KIND_SPECIAL_N,
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW
    ].contains(&status_kind)
    || VarModule::is_flag(boma.object(), vars::common::instance::AURA_IN_MOVE)
    || VarModule::is_flag(boma.object(), vars::common::status::AURA_STATUS_ATTACKED)
}

// a kinetic energy's speed, (0, 0) while it's off
unsafe fn energy_speed(boma: &mut BattleObjectModuleAccessor, id: i32) -> (f32, f32) {
    if !KineticModule::is_enable_energy(boma, id) {
        return (0.0, 0.0);
    }
    let energy = KineticModule::get_energy(boma, id) as *mut smash::app::KineticEnergy;
    (lua_bind::KineticEnergy::get_speed_x(energy), lua_bind::KineticEnergy::get_speed_y(energy))
}

// carries a move farther: on top of its own movement, the rest of its Aura share is added from outside
// (KineticModule::add_speed_outside, as HDR does), so code reading the move's own speeds sees vanilla's.
// gravity counts only while rising, so a launch goes Aura times as high and falls as usual
unsafe fn move_farther(boma: &mut BattleObjectModuleAccessor, aura: f32) {
    if aura == 1.0 || StopModule::is_stop(boma) || !is_in_move(boma) {
        return;
    }
    let (motion_x, motion_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
    let (stop_x, stop_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    let (_, gravity_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    let x = motion_x + stop_x;
    let y = if boma.is_situation(*SITUATION_KIND_AIR) { motion_y + stop_y + gravity_y.max(0.0) } else { 0.0 };
    let push = Vector3f::new(x * (aura - 1.0), y * (aura - 1.0), 0.0);
    KineticModule::add_speed_outside(boma, *KINETIC_OUTSIDE_ENERGY_TYPE_WIND_NO_ADDITION, &push);
}

// where the aura goes: both hands, both feet if the model has no hands, or the middle of the body if it
// has neither. kept in AURA_SPOT, 0 = not worked out yet
const SPOT_HANDS: i32 = 1;
const SPOT_FEET: i32 = 2;
const SPOT_CENTER: i32 = 3;

// the model a mod folder has for this fighter's costume, found by the fighter's own name
unsafe fn modded_model(boma: &mut BattleObjectModuleAccessor) -> Option<std::path::PathBuf> {
    let agent = boma.object().agent_kind_hash.hash;
    let model = format!("model/body/c{:02}/model.numshb", boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR));
    config::entries("sd:/ultimate/mods")
        .filter(|folder| !folder.file_name().to_string_lossy().starts_with('.'))
        .flat_map(|folder| config::entries(folder.path().join("fighter")))
        .filter(|fighter| hash40(&format!("fighter_kind_{}", fighter.file_name().to_string_lossy())) == agent)
        .map(|fighter| fighter.path().join(&model))
        .find(|path| path.exists())
}

// a model file lists the bones its vertices follow, so one with no hands never names a hand. the names:
// the game's own bones, plus the usual words on custom skeletons. read a piece at a time (a model can be
// 25 MB), keeping each piece's tail so a name cut in two is still found
fn model_spot(path: &std::path::Path) -> Option<i32> {
    use std::io::Read;
    const HANDS: [&[u8]; 4] = [b"handl\0", b"handr\0", b"finger", b"wrist"];
    const FEET: [&[u8]; 3] = [b"footl\0", b"footr\0", b"ankle"];
    const TAIL: usize = 8;
    let mut file = std::fs::File::open(path).ok()?;
    let mut buffer = vec![0; 0x10000 + TAIL];
    let mut kept = 0;
    let mut has_feet = false;
    loop {
        let read = file.read(&mut buffer[kept..]).ok()?;
        if read == 0 {
            return Some(if has_feet { SPOT_FEET } else { SPOT_CENTER });
        }
        let end = kept + read;
        buffer[kept..end].make_ascii_lowercase();
        let has = |name: &&[u8]| buffer[..end].windows(name.len()).any(|window| window == *name);
        if HANDS.iter().any(has) {
            return Some(SPOT_HANDS);
        }
        has_feet = has_feet || FEET.iter().any(has);
        kept = end.min(TAIL);
        buffer.copy_within(end - kept..end, 0);
    }
}

// a modded costume's model decides for itself; vanilla's handless models are known
unsafe fn aura_spot(boma: &mut BattleObjectModuleAccessor) -> i32 {
    let spot = VarModule::get_int(boma.object(), vars::common::instance::AURA_SPOT);
    if spot != 0 {
        return spot;
    }
    let spot = match modded_model(boma).and_then(|path| model_spot(&path)) {
        Some(spot) => spot,
        None if [*FIGHTER_KIND_KIRBY, *FIGHTER_KIND_PURIN].contains(&boma.kind()) => SPOT_FEET,
        None => SPOT_HANDS
    };
    VarModule::set_int(boma.object(), vars::common::instance::AURA_SPOT, spot);
    spot
}

// the joints it follows there. R.O.B.'s skeleton names its hands differently
unsafe fn aura_joints(boma: &mut BattleObjectModuleAccessor) -> &'static [&'static str] {
    match aura_spot(boma) {
        SPOT_FEET => &["footl", "footr"],
        SPOT_CENTER => &["hip"],
        _ if boma.kind() == *FIGHTER_KIND_ROBOT => &["havel", "haver"],
        _ => &["handl", "handr"]
    }
}

// kills both aura effects and clears their handles
unsafe fn kill_aura_effects(boma: &mut BattleObjectModuleAccessor) {
    for id in [vars::common::instance::AURA_EFFECT_L, vars::common::instance::AURA_EFFECT_R] {
        let handle = VarModule::get_int(boma.object(), id) as u32;
        if handle != 0 {
            EffectModule::kill(boma, handle, false, false);
            VarModule::set_int(boma.object(), id, 0);
        }
    }
}

// the aura on their hands (or feet, or center), always on while they're alive, sized by their Aura like
// Lucario's
unsafe fn aura_effects(boma: &mut BattleObjectModuleAccessor, aura: f32) {
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY]) {
        kill_aura_effects(boma);
        return;
    }
    let t = ((aura - MIN_SCALE_AURA) / (MAX_SCALE_AURA - MIN_SCALE_AURA)).clamp(0.0, 1.0);
    let size = MIN_SCALE + (MAX_SCALE - MIN_SCALE) * t;
    let ids = [vars::common::instance::AURA_EFFECT_L, vars::common::instance::AURA_EFFECT_R];
    for (id, joint) in ids.iter().zip(aura_joints(boma)) {
        let mut handle = VarModule::get_int(boma.object(), *id) as u32;
        if handle == 0 || !EffectModule::is_exist_effect(boma, handle) {
            handle = EffectModule::req_follow(boma, Hash40::new(AURA_EFFECT), Hash40::new(joint), &Vector3f::zero(), &Vector3f::zero(), size, false, 0, 0, 0, 0, 0, false, false) as u32;
            if handle == 0 {
                handle = EffectModule::req_follow(boma, Hash40::new(AURA_EFFECT_FALLBACK), Hash40::new(joint), &Vector3f::zero(), &Vector3f::zero(), size, false, 0, 0, 0, 0, 0, false, false) as u32;
            }
            VarModule::set_int(boma.object(), *id, handle as i32);
        }
        if handle != 0 {
            EffectModule::set_scale(boma, handle, &Vector3f::new(size, size, size));
        }
    }
}

// a fighter starting a match: where its aura goes is worked out again
unsafe extern "C" fn aura_fighter_start(fighter: &mut L2CFighterCommon) {
    VarModule::set_int(fighter.battle_object, vars::common::instance::AURA_SPOT, 0);
}

// every frame, every fighter (opff.rs): works out their Aura, keeps track of whether they're in a move,
// carries their moves farther, and keeps the aura effects up
pub unsafe extern "C" fn aura_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_aura_on() || !is_aura_fighter(boma) {
        return;
    }
    let stock = update_stock_aura(boma);
    let aura = (percent_aura(DamageModule::damage(boma, 0)) * stock).clamp(BOTTOM, CAP);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, aura);

    if boma.status() >= *FIGHTER_STATUS_KIND_SPECIAL_N
    && (0..8).any(|id| AttackModule::is_attack(boma, id, false)) {
        VarModule::on_flag(boma.object(), vars::common::status::AURA_STATUS_ATTACKED);
    }
    let in_move = is_in_move(boma);
    VarModule::set_flag(boma.object(), vars::common::instance::AURA_IN_MOVE, in_move);

    move_farther(boma, aura);
    aura_effects(boma, aura);
}

// a weapon spawning: it has no Aura yet, and its size hasn't taken it. weapons are reused, so this clears
// what the last one left
pub unsafe extern "C" fn aura_weapon_start(weapon: &mut L2CWeaponCommon) {
    let boma = &mut *weapon.module_accessor;
    if !VarModule::has_var_module(boma.object()) {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, 0.0);
}

// claude code: monado arts mode, Shulk's Monado Arts for everyone but Shulk (who keeps his
// own). shield + B starts a pick, the way Shulk's B does: tap it for the next art, or hold it past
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
unsafe fn is_monado_on() -> bool {
    config::modes().monado_arts && MONADO_BISECT != Some("nofighter")
}

// claude code: crash bisect builds, set at build time with DIVERGENCE_MONADO_BISECT:
// "nohud" = no Dionysus layout and no HUD calls; "nofighter" = layout only, no fighter code or param changes.
// unset = normal build
const MONADO_BISECT: Option<&str> = option_env!("DIVERGENCE_MONADO_BISECT");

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
const ART_SLOTS: [(f32, f32, f32, f32); ART_COUNT] = [
    (1.0, 1.0, 1.3, 1.0),
    (0.7, 1.0, 1.0, 1.0),
    (0.5, 0.8, 0.5, 0.6),
    (1.4, 0.65, 1.3, 1.0),
    (0.3, 1.25, 1.0, 1.2),
];

// the fighter params each art multiplies, from the override lists Jump, Speed and Shield pass to main
// 0x75d8f0. heights (jump_y, mini_jump_y, jump_aerial_y) are their *_height_mul, and the jump speeds
// follow from them in the param hook
const ART_PARAMS: [&[(&str, f32)]; ART_COUNT] = [
    &[
        ("jump_y", 2.0), ("mini_jump_y", 2.0), ("jump_aerial_y", 2.0), // jump_height_mul
        ("air_speed_x_stable", 1.7), // jump_air_speed_x_mul
        ("air_accel_y", 1.4), // jump_air_speed_y_mul
        ("air_speed_y_stable", 1.4), ("dive_speed_y", 1.4), // jump_air_speed_y_max_mul
        ("fly_speed_y_mul", 2.0), // jump_fly_speed_y_mul
    ],
    &[
        ("walk_speed_max", 1.7), ("walk_accel_mul", 1.7), // spd_walk_speed_mul
        ("dash_speed", 2.0), // spd_dash_speed_mul
        ("run_speed_max", 2.0), ("run_accel_mul", 2.0), // spd_run_speed_mul
        ("ground_brake", 2.0), // spd_ground_brake_mul
        ("air_speed_x_stable", 1.4), ("air_accel_x_mul", 1.4), // spd_air_speed_x_mul
        ("air_accel_y", 1.2), // spd_air_speed_y_mul
        ("jump_y", 0.7), ("mini_jump_y", 0.7), ("jump_aerial_y", 0.7), // spd_height_mul
        ("fly_speed_y_mul", 0.7), // spd_fly_speed_y_mul
    ],
    &[
        ("walk_speed_max", 0.6), ("walk_accel_mul", 0.6), // shield_walk_speed_mul
        ("dash_speed", 0.7), // shield_dash_speed_mul
        ("run_speed_max", 0.6), ("run_accel_mul", 0.6), // shield_run_speed_mul
        ("air_speed_x_stable", 0.6), ("air_accel_x_mul", 0.6), // shield_air_speed_x_mul
        ("jump_y", 0.8), ("mini_jump_y", 0.8), ("jump_aerial_y", 0.8), // shield_height_mul
        ("fly_speed_y_mul", 0.7), // shield_fly_speed_y_mul
    ],
    &[],
    &[],
];
// Shield's shield_endure_mul and shield_endure_regen_mul, on the common shield size and regen
const SHIELD_ENDURE_MUL: f32 = 2.0;
const SHIELD_ENDURE_REGEN_MUL: f32 = 2.0;
// Jump's jump_special_hi_height_mul
const SPECIAL_HI_HEIGHT_MUL: f32 = 1.5;

// the art glow: Shulk's own shulk_monad_<art> sets added to the common bank as sys_shulk_monad_<art>,
// or, while the common bank doesn't have them, the common buff glow tinted the art's colour
const GLOW_EFFECT: [&str; ART_COUNT] = ["sys_shulk_monad_jump", "sys_shulk_monad_speed", "sys_shulk_monad_shield", "sys_shulk_monad_buster", "sys_shulk_monad_smash"];
const GLOW_EFFECT_FALLBACK: &str = "sys_status_all_up";
const HUD_LAYOUT: &str = "ui/layout/hud/monado/layout.arc";
// Shulk's sounds, added to the common bank (se_common): the wheel's per-art sound when the pick moves to
// an art (main 0x11651e0, table 0x71044709e0), and the one art start plays (main 0x116b880, 0x1771c58b2f)
const PICK_SOUND: [&str; ART_COUNT] = ["se_common_monado_jump", "se_common_monado_speed", "se_common_monado_shield", "se_common_monado_buster", "se_common_monado_smash"];
const START_SOUND: &str = "se_common_monado_end";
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
const GAUGE_COLOR: [(f32, f32, f32); ART_COUNT] = [(0.1, 1.0, 0.1), (0.0, 0.62, 1.0), (1.0, 0.9, 0.0), (0.4, 0.0, 1.0), (1.0, 0.0, 0.0)];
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

// claude code: keep-alive debug: what effect_entry sees for one handle
unsafe fn log_effect_entry(tag: &str, handle: u32) {
    let manager = EFFECT_MANAGER;
    if manager.is_null() || (handle as i32) <= 0 {
        crate::log(&format!("[monado] {} handle {:#x}: manager {:p}, no entry", tag, handle, manager));
        return;
    }
    let table = *(manager as *const *mut u8);
    if table.is_null() {
        crate::log(&format!("[monado] {} handle {:#x}: manager {:p}, table null", tag, handle, manager));
        return;
    }
    let entry = table.add((handle >> 24) as usize * 0x300);
    crate::log(&format!(
        "[monado] {} handle {:#x}: table {:p}, entry +4 {:#x}, +0x2d7 {}, +0x260 {}, +0x2d2 {}",
        tag, handle, table, *(entry.add(4) as *const u32), *entry.add(0x2d7),
        *(entry.add(0x260) as *const f32), *entry.add(0x2d2)
    ));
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

// fighters whose own HUD part sits in the card's gauge slot get the HUD lifted just above it, by the
// frame of anim raise (studies/monado-hud.md, build.py RAISE_RANGE): frame f moves the HUD up f card
// units from the vanilla slot (y 52), and a part reaching y top needs y top + 53, so f = top + 1.
// a custom moveset's own gauge (src/hud_gauges.rs, read from its info_melee layout.arc at boot) wins over
// the base fighter's. base tops are info_melee_lct_player_00's part position + the part's visible panes
unsafe fn raise_frame(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let kind = boma.kind();
    let slot = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) as usize;
    let top = if let Some(top) = crate::hud_gauges::added_gauge_top_of(kind, slot) { top }
    else if kind == *FIGHTER_KIND_CLOUD { 57.0 }                                          // limit
    else if kind == *FIGHTER_KIND_MURABITO || kind == *FIGHTER_KIND_SHIZUE { 69.0 }       // set_parts_villager
    else if kind == *FIGHTER_KIND_INKLING || kind == *FIGHTER_KIND_PICKEL { 78.0 }        // ink / pickel
    else if kind == *FIGHTER_KIND_LITTLEMAC { 83.0 }                                      // ko
    else if kind == *FIGHTER_KIND_JACK { 91.0 }                                           // jack
    else if kind == *FIGHTER_KIND_TRAIL || kind == *FIGHTER_KIND_BRAVE { 114.0 }          // trail / brave (magic 101.8)
    else { return 0.0 };                                                                  // Kazuya's demon sits under the card
    (top + 1.0).max(0.0)
}

// plays a sound effect on the fighter
unsafe fn play_sound(boma: &mut BattleObjectModuleAccessor, sound: &str) {
    SoundModule::play_se(boma, Hash40::new(sound), true, false, false, false, enSEType(0));
}

// fighters who get the mode: everyone but Shulk
unsafe fn is_monado_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && boma.kind() != *FIGHTER_KIND_SHULK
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

// the param hook's question (function_hooks/get_param.rs): the art's multiplier for this fighter param
pub unsafe fn monado_param(boma: &mut BattleObjectModuleAccessor, param_type: u64, value: f32) -> f32 {
    if !is_monado_on() || !is_monado_fighter(boma) {
        return value;
    }
    let Some(art) = active_art(boma) else { return value };
    match ART_PARAMS[art].iter().find(|(name, _)| hash40(name) == param_type) {
        Some((_, mul)) => value * mul,
        None => value
    }
}

// whether the active art changes jump heights or gravity, so the jump speeds need working out again
pub unsafe fn monado_rebuilds_jumps(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_monado_on() && is_monado_fighter(boma) && matches!(active_art(boma), Some(JUMP | SPEED | SHIELD))
}

// the common shield params under Shield: shield_max (its size) and shield_recovery1 (its regen)
pub unsafe fn monado_common_param(boma: &mut BattleObjectModuleAccessor, param_hash: u64, value: f32) -> f32 {
    if !is_monado_on() || !is_monado_fighter(boma) || active_art(boma) != Some(SHIELD) {
        return value;
    }
    if param_hash == hash40("shield_max") {
        value * SHIELD_ENDURE_MUL
    } else if param_hash == hash40("shield_recovery1") {
        value * SHIELD_ENDURE_REGEN_MUL
    } else {
        value
    }
}

// the player's HUD card (studies/monado-hud.md). a missing Dionysus or layout only logs
unsafe fn monado_hud(boma: &mut BattleObjectModuleAccessor, action: dionysus_api::HudAction) {
    if MONADO_BISECT == Some("nohud") {
        return;
    }
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as u32;
    let _ = dionysus_api::hud_entry(entry, &action);
}

// the icon shows art `art`, the last one picked as the old icon sliding out, coloured if it can be
// picked and grey if it's on cooldown
unsafe fn hud_show_art(boma: &mut BattleObjectModuleAccessor, art: usize, sound: bool) {
    use dionysus_api::HudAction::*;
    if sound {
        play_sound(boma, PICK_SOUND[art]);
    }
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
    if cooldown(boma, art) > 0 {
        monado_hud(boma, Play(&format!("mode_empty_{:02}", art)));
    } else {
        monado_hud(boma, Play(&format!("mode_select_{:02}", art)));
    }
}

// slides the HUD icon out, once
unsafe fn hud_hide_art(boma: &mut BattleObjectModuleAccessor) {
    if VarModule::is_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN) {
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_ICON_SHOWN);
        monado_hud(boma, dionysus_api::HudAction::Play("mode_all_out"));
    }
}

// sets the four numbered multiplier slots (power 5th, reaction 3rd, damage 2nd, reaction 4th)
unsafe fn set_slots(boma: &mut BattleObjectModuleAccessor, (power, reaction, damage, blown): (f32, f32, f32, f32)) {
    AttackModule::set_power_mul_5th(boma, power);
    AttackModule::set_reaction_mul_3rd(boma, reaction);
    DamageModule::set_damage_mul_2nd(boma, damage);
    DamageModule::set_reaction_mul_4th(boma, blown);
}

// kills the art glow and clears its handle
unsafe fn kill_glow(boma: &mut BattleObjectModuleAccessor) {
    let handle = VarModule::get_int(boma.object(), vars::common::instance::MONADO_EFFECT) as u32;
    if handle != 0 {
        EffectModule::kill(boma, handle, false, false);
        VarModule::set_int(boma.object(), vars::common::instance::MONADO_EFFECT, 0);
    }
}

// the glow stays up for the whole art; an effect cut off (status change, hitlag) is asked for again
unsafe fn keep_glow(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let handle = VarModule::get_int(boma.object(), vars::common::instance::MONADO_EFFECT) as u32;
    if handle != 0 && EffectModule::is_exist_effect(boma, handle) {
        return;
    }
    let mut handle = EffectModule::req_follow(boma, Hash40::new(GLOW_EFFECT[art]), Hash40::new("hip"), &Vector3f::zero(), &Vector3f::zero(), 1.0, false, 0, 0, 0, 0, 0, false, false) as u32;
    if handle == 0 {
        handle = EffectModule::req_follow(boma, Hash40::new(GLOW_EFFECT_FALLBACK), Hash40::new("hip"), &Vector3f::zero(), &Vector3f::zero(), 1.0, false, 0, 0, 0, 0, 0, false, false) as u32;
        if handle != 0 {
            let (r, g, b) = ART_COLOR[art];
            EffectModule::set_rgb(boma, handle, r, g, b);
        }
    }
    VarModule::set_int(boma.object(), vars::common::instance::MONADO_EFFECT, handle as i32);
}

// Shulk's activation flash (effect_specialn<art>): sys_equip_end on both feet, scale 0.4, the art's colour
unsafe fn start_flash(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let (r, g, b) = ART_COLOR[art];
    for joint in ["footr", "footl"] {
        let handle = EffectModule::req_follow(boma, Hash40::new("sys_equip_end"), Hash40::new(joint), &Vector3f::zero(), &Vector3f::zero(), 0.4, false, 0, 0, 0, 0, 0, false, false) as u32;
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
    set_slots(boma, ART_SLOTS[art]);
    start_flash(boma, art);
    play_sound(boma, START_SOUND);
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
    EffectModule::req_follow(boma, Hash40::new(effect), Hash40::new("top"), &Vector3f::new(x, y, z), &Vector3f::zero(), 1.0, false, 0, 0, 0, 0, 0, false, false) as u32
}

// kill the effect whose handle is in work int `id`, and clear it
unsafe fn kill_kept(boma: &mut BattleObjectModuleAccessor, id: i32) {
    let handle = VarModule::get_int(boma.object(), id) as u32;
    if handle != 0 {
        EffectModule::kill(boma, handle, false, false);
        VarModule::set_int(boma.object(), id, 0);
    }
}

// the wheel, each frame it's open (main 0x1168dd0 / 0x116d930): it opens out over circle_menu_zoom_frame,
// each art's symbol (grey if on cooldown) at its spot round the fighter, the pointed one full size
unsafe fn wheel_tick(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let open = VarModule::get_int(object, vars::common::instance::MONADO_WHEEL_FRAME) + 1;
    VarModule::set_int(object, vars::common::instance::MONADO_WHEEL_FRAME, open);
    let zoom = open.min(WHEEL_ZOOM_FRAME) as f32 / WHEEL_ZOOM_FRAME as f32;
    let size = PostureModule::scale(boma);
    let center = VarModule::get_int(object, vars::common::instance::MONADO_CENTER_EFFECT) as u32;
    if center == 0 || !EffectModule::is_exist_effect(boma, center) {
        if center != 0 {
            crate::log(&format!("[monado] wheel centre ran out, wheel open {} frames", open));
        }
        let handle = EffectModule::req_follow(boma, Hash40::new(WHEEL_CENTER), Hash40::new("bust"), &Vector3f::zero(), &Vector3f::zero(), 1.0, false, 0, 0, 0, 0, 0, false, false) as u32;
        VarModule::set_int(object, vars::common::instance::MONADO_CENTER_EFFECT, handle as i32);
    }
    let pointed = VarModule::get_int(object, vars::common::instance::MONADO_SELECT) - 1;
    // frames since the pointed art's effect on top was spawned (Shulk's work int 0x100000d0), counted
    // every frame the wheel is open
    let age = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME) + 1;
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_FRAME, age);
    if pointed >= 0 {
        let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
        if sector == 0 || !EffectModule::is_exist_effect(boma, sector) {
            if sector != 0 {
                crate::log(&format!("[monado] wheel art effect gone after {} frames", age));
            }
            wheel_point(boma, pointed as usize);
        } else if age > WHEEL_HOLD_FRAME {
            set_effect_time_scale(sector, WHEEL_HOLD_RATE);
        }
    }
    let age = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME);
    // the pointed art's effect on top plays 44 frames, then holds still (WHEEL_HOLD_FRAME). one a status
    // change took is asked for again, and logged with how long it lasted
    for art in 0..ART_COUNT {
        let id = vars::common::instance::MONADO_SYMBOL_JUMP + art as i32;
        let (spot_x, spot_y) = WHEEL_SPOT[art];
        let pos = Vector3f::new(
            PostureModule::pos_x(boma) + spot_x * zoom * size,
            PostureModule::pos_y(boma) + (WHEEL_HEIGHT + spot_y * zoom) * size,
            PostureModule::pos_z(boma),
        );
        let scale = if art as i32 == pointed { zoom } else { zoom * 0.5 } * size;
        // the symbol changes kind when the cooldown starts or ends: an _impossible handle is kept negative
        let ready = cooldown(boma, art) == 0;
        let kept = VarModule::get_int(object, id);
        let mut handle = kept.unsigned_abs();
        if kept != 0 && (kept > 0) != ready {
            EffectModule::kill(boma, handle, false, false);
            handle = 0;
        }
        let frame_id = vars::common::instance::MONADO_SYMBOL_FRAME_JUMP + art as i32;
        if handle == 0 || !EffectModule::is_exist_effect(boma, handle) {
            if handle != 0 {
                crate::log(&format!("[monado] wheel symbol {} gone, wheel open {} frames", art, open));
            }
            let effect = if ready { WHEEL_SYMBOL[art] } else { WHEEL_IMPOSSIBLE[art] };
            handle = effect_at(boma, effect, &pos, scale);
            offset_to_camera(boma, effect, WHEEL_CAMERA_OFFSET);
            VarModule::set_int(object, id, if ready { handle as i32 } else { -(handle as i32) });
            // Shulk zeroes the art's counter when he spawns its symbol (main 0x116b490), not its _impossible
            if ready {
                // -1: the new effect's own setup runs after this frame's writes, so a skip written on the spawn frame is
                // lost (symbols freeze at frame 1). the skip goes in a frame later, as in Shulk's tick
                VarModule::set_int(object, frame_id, -1);
            }
        }
        if handle != 0 {
            let alpha = if art as i32 == pointed { 1.0 } else if ready { WHEEL_ALPHA_OTHER } else { WHEEL_ALPHA_IMPOSSIBLE };
            EffectModule::set_alpha(boma, handle, alpha);
            EffectModule::set_pos(boma, handle, &pos);
            EffectModule::set_scale(boma, handle, &Vector3f::new(scale, scale, 1.0));
            // hold it still (WHEEL_SYMBOL_SKIP and the rest above)
            let frame = VarModule::get_int(object, frame_id);
            if ready {
                if frame == 0 {
                    set_effect_time_scale(handle, WHEEL_SYMBOL_SKIP);
                } else if frame > 0 {
                    set_effect_time_scale(handle, WHEEL_HOLD_RATE);
                    if frame > 1 {
                        set_effect_stop(handle, true);
                    }
                }
            } else if age > WHEEL_HOLD_FRAME && frame > WHEEL_IMPOSSIBLE_HOLD_FRAME {
                set_effect_time_scale(handle, WHEEL_HOLD_RATE);
            }
        }
        if art == 0 && (open == 3 || open == 60) {
            log_effect_entry(&format!("symbol 0 open {}", open), handle);
        }
        if art as i32 == pointed {
            let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
            if sector != 0 {
                EffectModule::set_pos(boma, sector, &pos);
                EffectModule::set_scale(boma, sector, &Vector3f::new(scale, scale, 1.0));
            }
        }
        wheel_gauge(boma, art, &pos, scale, zoom, open);
        let frame = VarModule::get_int(object, frame_id);
        VarModule::set_int(object, frame_id, frame + 1);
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
        let (r, g, b) = GAUGE_COLOR[art];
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
    let effect = if cooldown(boma, art) == 0 { WHEEL_SECTOR[art] } else { WHEEL_IMPOSSIBLE[art] };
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
    }
    for art in 0..ART_COUNT {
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
    set_slots(boma, (1.0, 1.0, 1.0, 1.0));
    kill_glow(boma);
    monado_hud(boma, dionysus_api::HudAction::Play("gauge_all_out"));
    hud_hide_art(boma);
}

// a tap: the next art's pick sound and its effect on top now, the art itself (and the HUD) only once no
// other tap comes for neutral_frame (Shulk's param_special_n, 30)
unsafe fn tap_scroll(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let Some(art) = next_art(boma) else { return };
    play_sound(boma, PICK_SOUND[art]);
    kill_kept(boma, vars::common::instance::MONADO_SECTOR_EFFECT);
    let handle = effect_on_top(boma, WHEEL_SECTOR[art]);
    offset_to_camera(boma, WHEEL_SECTOR[art], WHEEL_TOP_CAMERA_OFFSET);
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_EFFECT, handle as i32);
    VarModule::set_int(object, vars::common::instance::MONADO_SECTOR_FRAME, 0);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING, art as i32 + 1);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING_FRAME, TAP_WAIT_FRAME);
}

// the air statuses a pick can start from
unsafe fn pick_air_statuses() -> [i32; 4] {
    [*FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL]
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
    if cooldown(boma, art) == 0 {
        hud_show_art(boma, art, false);
        start_art(boma, art);
    }
}

// the next art a tap picks: the one after the one waiting (or the last picked), passing over arts on
// cooldown
unsafe fn next_art(boma: &mut BattleObjectModuleAccessor) -> Option<usize> {
    let pending = VarModule::get_int(boma.object(), vars::common::instance::MONADO_PENDING);
    let last = if pending > 0 { pending } else { VarModule::get_int(boma.object(), vars::common::instance::MONADO_LAST) };
    (1..=ART_COUNT)
        .map(|step| (last as usize + step - 1) % ART_COUNT)
        .find(|art| cooldown(boma, *art) == 0)
}

// the wheel's sectors (main 0x11651e0), by the stick's angle in degrees: jump from 125 round to -160,
// speed -160 to -90, shield -90 to -20, buster -20 to 55, smash 55 to 125. an art on cooldown isn't picked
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
    if cooldown(boma, art) == 0 { Some(art) } else { None }
}

// while B is held in shield, it can't roll, dodge, jump or up-B out, so the stick only points the wheel.
// only touched in shield: a status the fighter leaves shield for sets its own transitions
// in the air (jump or fall) the same goes for air dodge, specials and the double jump
unsafe fn lock_shield(boma: &mut BattleObjectModuleAccessor, lock: bool) {
    let groups = if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD]) {
        [*FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ESCAPE, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_JUMP, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_SPECIAL]
    } else if boma.is_status_one_of(&pick_air_statuses()) {
        [*FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ESCAPE, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL]
    } else {
        return;
    };
    for group in groups {
        if lock {
            WorkModule::unable_transition_term_group(boma, group);
        } else {
            WorkModule::enable_transition_term_group(boma, group);
        }
    }
}

// closes an open pick: menu and wheel flags off, shield unlocked, wheel gone
unsafe fn close_menu(boma: &mut BattleObjectModuleAccessor) {
    if VarModule::is_flag(boma.object(), vars::common::instance::MONADO_MENU) {
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_MENU);
        VarModule::off_flag(boma.object(), vars::common::instance::MONADO_WHEEL);
        lock_shield(boma, false);
    }
    wheel_close(boma);
}

// the pick: shield + B both held (not up-B) starts it, from any status; B let go before circle_menu_frame is a tap; held longer,
// the wheel opens and letting go starts the art the stick points at
unsafe fn monado_menu(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::MONADO_MENU) {
        // guard and B both held, in any order and from any status (hitstun included), starts a pick. the
        // buffered guard / B presses are cleared so no air dodge or special comes after. a B press that
        // went to an up-B is spent: holding B on through the up-B and adding guard opens nothing
        if !boma.is_button_on(Buttons::Special) {
            VarModule::off_flag(object, vars::common::instance::MONADO_B_SPENT);
        }
        if !boma.is_button_on(Buttons::Guard) || !boma.is_button_on(Buttons::Special)
        || VarModule::is_flag(object, vars::common::instance::MONADO_B_SPENT) {
            return;
        }
        if boma.is_cat_flag(Cat1::SpecialHi) {
            VarModule::on_flag(object, vars::common::instance::MONADO_B_SPENT);
            return;
        }
        ControlModule::clear_command(boma, true);
        VarModule::on_flag(object, vars::common::instance::MONADO_MENU);
        crate::log(&format!("[monado] pick start, status {:#x}, buttons {:#x}", StatusModule::status_kind(boma), ControlModule::get_button(boma)));
        VarModule::set_int(object, vars::common::instance::MONADO_MENU_FRAME, 0);
        VarModule::set_int(object, vars::common::instance::MONADO_SELECT, 0);
        lock_shield(boma, true);
        return;
    }
    if boma.is_button_on(Buttons::Special) {
        let frame = VarModule::get_int(object, vars::common::instance::MONADO_MENU_FRAME) + 1;
        VarModule::set_int(object, vars::common::instance::MONADO_MENU_FRAME, frame);
        lock_shield(boma, true);
        if frame < CIRCLE_MENU_FRAME {
            return;
        }
        if !VarModule::is_flag(object, vars::common::instance::MONADO_WHEEL) {
            VarModule::on_flag(object, vars::common::instance::MONADO_WHEEL);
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
    // a tap scrolls to the next art (its pick sound plays now); a wheel pick already played its sound
    // when the stick reached it
    let wheel = VarModule::is_flag(object, vars::common::instance::MONADO_WHEEL);
    crate::log(&format!("[monado] B let go after {} frames, wheel {}, status {:#x}, buttons {:#x}",
        VarModule::get_int(object, vars::common::instance::MONADO_MENU_FRAME), wheel, StatusModule::status_kind(boma), ControlModule::get_button(boma)));
    if !wheel {
        // a tap (B let go before the wheel opened) scrolls; Shulk goes straight to the wheel on a hold, so
        // nothing shows on the press
        VarModule::off_flag(object, vars::common::instance::MONADO_MENU);
        lock_shield(boma, false);
        tap_scroll(boma);
        return;
    }
    // the pointed art's effect, held still while the wheel was open, plays on to its end (Shulk's release
    // branch, flag 0x200000e8: time scale 1.0, stop flag off); the rest of the wheel goes
    let sector = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_EFFECT) as u32;
    finish_art_effect(boma);
    close_menu(boma);
    VarModule::set_int(object, vars::common::instance::MONADO_PENDING, 0);
    let select = VarModule::get_int(object, vars::common::instance::MONADO_SELECT);
    let art = if select > 0 { Some(select as usize - 1) } else { None };
    match art {
        Some(art) => {
            hud_show_art(boma, art, !wheel);
            start_art(boma, art);
        }
        None if active_art(boma).is_none() => hud_hide_art(boma),
        None => {}
    }
}

// Jump's up-B height: upward speed in SPECIAL_HI gets the extra half on top
unsafe fn special_hi_height(boma: &mut BattleObjectModuleAccessor) {
    if active_art(boma) != Some(JUMP) || !boma.is_status(*FIGHTER_STATUS_KIND_SPECIAL_HI) || StopModule::is_stop(boma) {
        return;
    }
    let (_, motion_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
    let (_, stop_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    let (_, gravity_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    let y = motion_y + stop_y + gravity_y;
    if y > 0.0 {
        let push = Vector3f::new(0.0, y * (SPECIAL_HI_HEIGHT_MUL - 1.0), 0.0);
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
// cooldowns, no pick, nothing on screen, the HUD part on, lifted for fighters with their own gauge.
// on_start runs once a match; a training reset runs the fighter's init again (the vtable on_init
// Training Modpack hooks), so this sits on both
unsafe extern "C" fn monado_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_monado_on() || !is_monado_fighter(boma) {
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
    set_slots(boma, (1.0, 1.0, 1.0, 1.0));
    hud_hide_art(boma);
    monado_hud(boma, Play("gauge_all_off"));
    let object = boma.object();
    for id in [vars::common::instance::MONADO_ART, vars::common::instance::MONADO_ACTIVE_FRAME, vars::common::instance::MONADO_LAST,
               vars::common::instance::MONADO_EFFECT, vars::common::instance::MONADO_FLASH_TIER, vars::common::instance::MONADO_SELECT,
               vars::common::instance::MONADO_PENDING, vars::common::instance::MONADO_PENDING_FRAME] {
        VarModule::set_int(object, id, 0);
    }
    for art in 0..ART_COUNT {
        VarModule::set_int(object, vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32, 0);
    }
    VarModule::off_flag(object, vars::common::instance::MONADO_MENU);
    VarModule::off_flag(object, vars::common::instance::MONADO_WHEEL);
    VarModule::off_flag(object, vars::common::instance::MONADO_ICON_SHOWN);
    // the HUD part goes on at the fighter's first frame (hud_setup): at on_start the entry id and costume
    // slot aren't set yet (both read 0), so every fighter's HUD call landed on player 1's card
    VarModule::off_flag(object, vars::common::instance::MONADO_HUD_SET);
}

// the HUD part on, cleared, and lifted for fighters with their own gauge, once per reset
unsafe fn hud_setup(boma: &mut BattleObjectModuleAccessor) {
    use dionysus_api::HudAction::*;
    if MONADO_BISECT == Some("nohud") || VarModule::is_flag(boma.object(), vars::common::instance::MONADO_HUD_SET) {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::MONADO_HUD_SET);
    monado_hud(boma, Play("mode_all_out"));
    monado_hud(boma, Play("gauge_all_off"));
    monado_hud(boma, Show("monado", true));
    let raise = raise_frame(boma);
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as u32;
    let result = dionysus_api::hud_entry(entry, &Frame("raise", raise));
    crate::log(&format!("[monado] entry {} kind {} slot {}: Frame(raise, {}) -> {:?}", entry, boma.kind(),
        WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR), raise, result));
}

// every frame, every fighter (opff.rs): cooldowns and the active art count down, the pick runs, the glow
// stays up. a KO ends the art and the pick
pub unsafe extern "C" fn monado_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_monado_on() || !is_monado_fighter(boma) {
        return;
    }
    hud_setup(boma);
    let object = boma.object();
    for art in 0..ART_COUNT {
        let id = vars::common::instance::MONADO_COOLDOWN_JUMP + art as i32;
        let left = VarModule::get_int(object, id);
        if left > 0 {
            VarModule::set_int(object, id, left - 1);
        }
    }
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY]) {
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
    special_hi_height(boma);
    hud_tick(boma, art, left);
}

// the HUD layout goes on every card, once, if config.toml lists the mode at all (it can't be taken off again).
// its root part starts hidden and only Show("monado", true) brings it up, so Shulk's card and matches with
// the mode off stay clear
fn monado_hud_layout() {
    static ADDED: std::sync::Once = std::sync::Once::new();
    if !config::config().mode_listed("monado_arts") || MONADO_BISECT == Some("nohud") {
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

// Witch Time mode: every fighter's hits slow the foe, by Bayonetta's own Witch Time formula (her vl.prc
// param_special_lw, main 0x8248a0 / 0x825080; studies/witch-time-mode.md). a hit counts if its hitbox traces
// back to a fighter: their body, articles or items
unsafe fn is_witch_on() -> bool {
    config::modes().witch_time
}

// slow_rate, base_slow_frame_max, base_slow_frame_min, damage_slow_rate_frame, slow_frame_max, recover_slow_frame
const WITCH_SLOW_RATE: i32 = 8;
const WITCH_BASE_MAX: f32 = 90.0;
const WITCH_BASE_MIN: f32 = 22.0;
const WITCH_PERCENT_FRAME: f32 = 0.3;
const WITCH_FRAME_MAX: i32 = 240;
const WITCH_RECOVER: f32 = 0.04;
// base_slow_frame_used_cost + base_slow_frame_success_cost: a hit is a use and a success at once
const WITCH_COST: f32 = 60.0 + 40.0;
// 0x1f3421e7d7, taken off for an indirect hit
const WITCH_INDIRECT_COST: f32 = 30.0;
// self_clock_effect_frame, screen_effect_fade_frame, the clock effect's length
const WITCH_SELF_FRAME: i32 = 30;
const WITCH_SCREEN_FADE: i32 = 4;
const WITCH_CLOCK_LENGTH: f32 = 60.0;

// her effects and sounds, merged into the common banks (studies/aura-effect, studies/monado-sounds)
const WITCH_START: &str = "sys_bayonetta_witchtime_start";
const WITCH_SLOW: &str = "sys_bayonetta_witchtime_slow";
const WITCH_CLOCK: &str = "sys_bayonetta_witchtime_clock";
const WITCH_END: &str = "sys_bayonetta_witchtime_end";
const WITCH_SCREEN: &str = "bayonetta_witchtime_screen2";
const WITCH_START_SOUND: &str = "se_common_witchtime_start";
const WITCH_LOOP_SOUND: &str = "se_common_witchtime_loop";
const WITCH_END_SOUND: &str = "se_common_witchtime_end";

// the fighters (by entry) slowed now, the screen effect stays while any is
static mut WITCH_SLOWED: [bool; 8] = [false; 8];

// the fighter a hitbox's object traces back to, itself if it's one
unsafe fn hit_owner(attacker_id: u32) -> Option<u32> {
    if !sv_battle_object::is_active(attacker_id) {
        return None;
    }
    let mut owner = attacker_id;
    if sv_battle_object::category(attacker_id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        owner = TeamModule::team_owner_id(sv_battle_object::module_accessor(attacker_id)) as u32;
    }
    if owner == *BATTLE_OBJECT_ID_INVALID as u32
    || !sv_battle_object::is_active(owner)
    || sv_battle_object::category(owner) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return None;
    }
    Some(owner)
}

// true if the hit is indirect: the byte vanilla reads off the hitbox (attack data +0x67), or with no hitbox
// left out, anything that isn't the fighter
unsafe fn witch_indirect(attacker: *mut BattleObjectModuleAccessor) -> bool {
    for id in 0..8 {
        if AttackModule::is_attack(attacker, id, false) {
            let data = AttackModule::attack_data(attacker, id, false) as *const u8;
            if !data.is_null() {
                return *data.add(0x67) == 0;
            }
        }
    }
    !(*attacker).is_fighter()
}

// a hit landed: Witch Time notes it, and a crit shows
#[skyline::hook(offset = 0x67a7b0)]
unsafe extern "C" fn collision_hit_hook(manager: u64, attacker_id: u32, foe_id: u32, damage: f32, kind: i32, meteor: bool) -> u64 {
    if !is_witch_on() && !is_crit_on() {
        return original!()(manager, attacker_id, foe_id, damage, kind, meteor);
    }
    if is_witch_on() {
        witch_hit(attacker_id, foe_id, damage);
    }
    let result = original!()(manager, attacker_id, foe_id, damage, kind, meteor);
    if is_crit_on()
    && sv_battle_object::is_active(foe_id)
    && sv_battle_object::category(foe_id) == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        let foe = &mut *sv_battle_object::module_accessor(foe_id);
        if VarModule::has_var_module(foe.object()) {
            crit_show(foe);
        }
    }
    result
}

// Witch Time's checks and formula: the foe keeps the longest base slow and whose it is until they can be slowed
// (witch_apply)
unsafe fn witch_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    if damage <= 0.0
    || !sv_battle_object::is_active(foe_id)
    || sv_battle_object::category(foe_id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return;
    }
    let Some(owner_id) = hit_owner(attacker_id) else { return };
    if owner_id == foe_id {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    let foe = &mut *sv_battle_object::module_accessor(foe_id);
    if !VarModule::has_var_module(owner.object()) || !VarModule::has_var_module(foe.object()) {
        return;
    }
    let mut base = WITCH_BASE_MAX - VarModule::get_float(owner.object(), vars::common::instance::WITCH_PENALTY);
    if witch_indirect(sv_battle_object::module_accessor(attacker_id)) {
        base -= WITCH_INDIRECT_COST;
    }
    base = base.clamp(WITCH_BASE_MIN, WITCH_BASE_MAX);
    if base > VarModule::get_float(foe.object(), vars::common::instance::WITCH_PENDING) {
        VarModule::set_float(foe.object(), vars::common::instance::WITCH_PENDING, base);
        VarModule::set_int(foe.object(), vars::common::instance::WITCH_ATTACKER, owner_id as i32);
    }
}

// a foe's percent for the formula. in stamina, the share of their HP that's gone
unsafe fn witch_percent(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let manager = function_hooks::fighter_manager();
    if smash::app::FighterUtil::is_hp_mode(boma) && !manager.is_null() && (0..8).contains(&entry) {
        let info = lua_bind::FighterManager::get_fighter_information(manager, smash::app::FighterEntryID(entry));
        if !info.is_null() {
            let max = lua_bind::FighterInformation::hit_point_max(info, false);
            if max > 0.0 {
                return (1.0 - lua_bind::FighterInformation::hit_point(info) / max).clamp(0.0, 1.0) * 100.0;
            }
        }
    }
    DamageModule::damage(boma, 0)
}

// one of her effects on a fighter
unsafe fn witch_effect(boma: &mut BattleObjectModuleAccessor, effect: &str, joint: &str, pos: &Vector3f) -> u32 {
    EffectModule::req_follow(boma, Hash40::new(effect), Hash40::new(joint), pos, &Vector3f::zero(), 1.0, true,
        *EFFECT_SUB_ATTRIBUTE_NO_SLOW as u32, 0, -1, 0, 0, false, false) as u32
}

// a clock effect, its one turn lasting the frames given
unsafe fn witch_clock(boma: &mut BattleObjectModuleAccessor, joint: &str, pos: &Vector3f, frames: i32) -> u32 {
    let handle = witch_effect(boma, WITCH_CLOCK, joint, pos);
    if handle != 0 {
        EffectModule::set_rate(boma, handle, WITCH_CLOCK_LENGTH / frames as f32);
    }
    handle
}

// the attacker's side of a slow starting: her flash, clock and sound
unsafe fn witch_attacker_start(boma: &mut BattleObjectModuleAccessor) {
    witch_attacker_clear(boma);
    let pos = Vector3f { x: 0.0, y: 12.0, z: 0.0 };
    let slow = witch_effect(boma, WITCH_SLOW, "top", &pos);
    witch_effect(boma, WITCH_START, "top", &pos);
    let clock = witch_clock(boma, "top", &pos, WITCH_SELF_FRAME);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_SLOW, slow as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_CLOCK, clock as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, WITCH_SELF_FRAME);
    if EffectModule::is_exist_common(boma, Hash40::new("color_normal")) {
        EffectModule::remove_common(boma, Hash40::new("color_normal"));
    }
    EffectModule::req_common(boma, Hash40::new("color_normal"), 0.0);
    play_sound(boma, WITCH_START_SOUND);
}

// the attacker's effects off
unsafe fn witch_attacker_clear(boma: &mut BattleObjectModuleAccessor) {
    kill_kept(boma, vars::common::instance::WITCH_SELF_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_SELF_CLOCK);
    if VarModule::get_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME) > 0 {
        EffectModule::remove_common(boma, Hash40::new("color_normal"));
    }
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, 0);
}

// the attacker's side each frame: the penalty wears off, the clock runs out
unsafe fn witch_attacker_tick(boma: &mut BattleObjectModuleAccessor) {
    let penalty = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENALTY) - WITCH_RECOVER;
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENALTY, penalty.max(0.0));
    let left = VarModule::get_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME);
    if left > 1 {
        VarModule::set_int(boma.object(), vars::common::instance::WITCH_SELF_FRAME, left - 1);
    } else if left == 1 {
        witch_attacker_clear(boma);
        witch_effect(boma, WITCH_END, "top", &Vector3f { x: 0.0, y: 12.0, z: 0.0 });
    }
}

// the foe's effects, loop sound and screen effect off
unsafe fn witch_foe_clear(boma: &mut BattleObjectModuleAccessor) {
    kill_kept(boma, vars::common::instance::WITCH_FOE_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_FOE_CLOCK);
    if !VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::WITCH_SLOWED);
    SoundModule::stop_se_handle(boma, VarModule::get_int(boma.object(), vars::common::instance::WITCH_SOUND), 0);
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if (0..8).contains(&entry) {
        WITCH_SLOWED[entry as usize] = false;
    }
    if (0..8).all(|entry| !WITCH_SLOWED[entry]) {
        EffectModule::remove_screen(boma, Hash40::new(WITCH_SCREEN), WITCH_SCREEN_FADE);
        play_sound(boma, WITCH_END_SOUND);
    }
}

// the foe's clock, purple glow, loop sound and screen effect
unsafe fn witch_foe_start(boma: &mut BattleObjectModuleAccessor, frames: i32) {
    kill_kept(boma, vars::common::instance::WITCH_FOE_SLOW);
    kill_kept(boma, vars::common::instance::WITCH_FOE_CLOCK);
    let slow = witch_effect(boma, WITCH_SLOW, "bust", &Vector3f::zero());
    let clock = witch_clock(boma, "bust", &Vector3f::zero(), frames);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_SLOW, slow as i32);
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_FOE_CLOCK, clock as i32);
    if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::WITCH_SLOWED);
    let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    if (0..8).contains(&entry) {
        WITCH_SLOWED[entry as usize] = true;
    }
    EffectModule::req_screen(boma, Hash40::new(WITCH_SCREEN), false, false, false);
    let sound = SoundModule::play_se(boma, Hash40::new(WITCH_LOOP_SOUND), true, false, false, false, enSEType(0));
    VarModule::set_int(boma.object(), vars::common::instance::WITCH_SOUND, sound as i32);
}

// a caught hit slows the foe, once they're out of hitlag and not grabbed. a shielded hit doesn't. a longer
// slow already running stays (SlowModule::set would cut it short)
unsafe fn witch_apply(boma: &mut BattleObjectModuleAccessor) {
    let base = VarModule::get_float(boma.object(), vars::common::instance::WITCH_PENDING);
    if base <= 0.0 || StopModule::is_stop(boma) || LinkModule::is_link(boma, *LINK_NO_CAPTURE) {
        return;
    }
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE]) {
        return;
    }
    let attacker_id = VarModule::get_int(boma.object(), vars::common::instance::WITCH_ATTACKER) as u32;
    let frames = ((WITCH_PERCENT_FRAME * witch_percent(boma) + base.floor()) as i32).min(WITCH_FRAME_MAX);
    let is_longer = frames > SlowModule::frame(boma, *FIGHTER_SLOW_KIND_NORMAL) as i32;
    if is_longer {
        SlowModule::set(boma, *FIGHTER_SLOW_KIND_NORMAL, WITCH_SLOW_RATE, frames, false, attacker_id);
        witch_foe_start(boma, frames);
    }
    if sv_battle_object::is_active(attacker_id) {
        let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
        let penalty = VarModule::get_float(attacker.object(), vars::common::instance::WITCH_PENALTY) + WITCH_COST;
        VarModule::set_float(attacker.object(), vars::common::instance::WITCH_PENALTY, penalty.min(WITCH_BASE_MAX - WITCH_BASE_MIN));
        if is_longer {
            witch_attacker_start(attacker);
        }
    }
}

// every frame, every fighter (opff.rs): both sides of Witch Time. a KO ends it
pub unsafe extern "C" fn witch_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_witch_on() || !boma.is_fighter() {
        return;
    }
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY]) {
        VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
        if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED) {
            SlowModule::clear(boma);
        }
        witch_foe_clear(boma);
        witch_attacker_clear(boma);
        return;
    }
    witch_attacker_tick(boma);
    witch_apply(boma);
    if VarModule::is_flag(boma.object(), vars::common::instance::WITCH_SLOWED)
    && SlowModule::frame(boma, *FIGHTER_SLOW_KIND_NORMAL) as i32 <= 0 {
        witch_foe_clear(boma);
    }
}

// match start and training reset: nothing pending, no penalty
unsafe extern "C" fn witch_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_witch_on() || !boma.is_fighter() {
        return;
    }
    witch_foe_clear(boma);
    witch_attacker_clear(boma);
    WITCH_SLOWED = [false; 8];
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENDING, 0.0);
    VarModule::set_float(boma.object(), vars::common::instance::WITCH_PENALTY, 0.0);
}

// crit mode: any fighter's hit can crit like Hero's smash attacks (param_critical in his vl.prc,
// FighterSpecializer_Brave::lot_critical; studies/crit-mode.md). a hit counts if its hitbox traces back to a
// fighter (hit_owner)
unsafe fn is_crit_on() -> bool {
    config::modes().crit
}

// one hit in 8 (rate), at twice the damage
const CRIT_RATE: i32 = 8;
const CRIT_POWER_MUL: f32 = 2.0;
// his crit sound, merged into se_common (studies/monado-sounds)
const CRIT_SOUND: &str = "se_common_crit_hit";
// the zoom's numbers, laid out like the common ones at FighterParamAccessor2's common params + 0xe30
#[repr(C)]
#[derive(Clone, Copy)]
struct CritZoom {
    frame: i32,
    slow_rate: i32,
    zoom_rate: f32,
    zoom_in_frame: i32,
    offset_x: f32,
    offset_y: f32,
    one_on_one: i32,
    bg_only_frame: i32,
}

// his param_critical. one_on_one: zooms only with two fighters left
const CRIT_ZOOM: CritZoom = CritZoom {
    frame: 40, slow_rate: 4, zoom_rate: 4.8, zoom_in_frame: 3, offset_x: 0.0, offset_y: 0.5, one_on_one: 1, bg_only_frame: 30
};

// starts a critical hit cut-in (zoom, slowdown, lightning backdrop). with kind -1 it reads the common params
#[skyline::from_offset(0x695f20)]
unsafe extern "C" fn critical_cut_in(owner: *mut BattleObjectModuleAccessor, foe_id: u32, pos: *const [f32; 4], kind: i32, param: u64, flags: u64, arg6: u64, arg7: u32) -> u64;

// his cut-in on a foe: the common params hold his numbers just for the call, since his own file isn't loaded without him
unsafe fn crit_cut_in(owner: &mut BattleObjectModuleAccessor, foe: &mut BattleObjectModuleAccessor) {
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let accessor = *((text + 0x52bc3b0) as *const usize);
    if accessor == 0 {
        return;
    }
    let common = *((accessor + 0x50) as *const usize);
    if common == 0 {
        return;
    }
    let mut bust = Vector3f::zero();
    ModelModule::joint_global_position(foe, Hash40::new("bust"), &mut bust, false);
    let pos = [bust.x, bust.y, 0.0, 0.0];
    let zoom = (common + 0xe30) as *mut CritZoom;
    let kept = *zoom;
    *zoom = CRIT_ZOOM;
    critical_cut_in(owner, foe.battle_object_id, &pos, -1, 0, 1, 0x10000, 0);
    *zoom = kept;
}

// the fighter whose hit on this foe crits, if it does. every hit rolls, each one of a multihit too. Hero's smash attacks roll on their own
unsafe fn crit_hit(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) -> Option<u32> {
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object()) {
        return None;
    }
    let foe = &mut *foe;
    let owner_id = hit_owner(attacker_id)?;
    if owner_id == foe.battle_object_id {
        return None;
    }
    let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
    if attacker.is_fighter() && attacker.kind() == *FIGHTER_KIND_BRAVE
    && attacker.is_status_one_of(&[*FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_LW4]) {
        return None;
    }
    // power (+0x20), 0 on windboxes
    let data = AttackModule::attack_data(attacker, id, is_abs) as *const f32;
    if data.is_null() || *data.add(8) <= 0.0 {
        return None;
    }
    if smash::app::sv_math::rand(hash40("fighter"), CRIT_RATE) == 0 { Some(owner_id) } else { None }
}

// a hit as DamageModule's two listeners get it: who hit, with which hitbox, absolute (throws) or not
unsafe fn crit_log(log: *const u8) -> (u32, i32, bool) {
    (*(log.add(0x24) as *const u32), *log.add(0x32) as i32, *log.add(0x35) != 0)
}

// the hit's damage (DamageModule's listener for event 8). on a crit, the power it's worked out from is doubled
#[skyline::hook(offset = 0x4026c0)]
unsafe extern "C" fn crit_damage_hook(damage_module: *const u64, event: *mut u8) {
    // claude code: every hit (crit mode or not) marks the foe inescapable or not (general_statuses/damage.rs)
    {
        let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
        let log = *(event.add(0x28) as *const *const u8);
        if !log.is_null() && *log.add(0x37) == 0 {
            let (attacker_id, id, is_abs) = crit_log(log);
            crate::fighters::common::general_statuses::damage::note_inescapable(foe, attacker_id, id, is_abs);
        }
    }
    if !is_crit_on() {
        return original!()(damage_module, event);
    }
    let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
    let log = *(event.add(0x28) as *const *const u8);
    // skipped by the original
    if *log.add(0x37) != 0 {
        return original!()(damage_module, event);
    }
    let (attacker_id, id, is_abs) = crit_log(log);
    let owner = crit_hit(foe, attacker_id, id, is_abs);
    // the knockback that follows goes by this
    if !foe.is_null() && (*foe).is_fighter() && VarModule::has_var_module((*foe).object()) {
        VarModule::set_flag((*foe).object(), vars::common::instance::CRIT_ROLLED, owner.is_some());
        VarModule::set_int((*foe).object(), vars::common::instance::CRIT_ATTACKER, attacker_id as i32);
    }
    let Some(owner_id) = owner else {
        return original!()(damage_module, event);
    };
    // the power for the damage, and for the percent the knockback reads
    let power = event.add(0x10) as *mut [f32; 2];
    let kept = *power;
    *power = [kept[0] * CRIT_POWER_MUL, kept[1] * CRIT_POWER_MUL];
    original!()(damage_module, event);
    *power = kept;
    VarModule::on_flag((*foe).object(), vars::common::instance::CRIT_PENDING);
    VarModule::set_int((*foe).object(), vars::common::instance::CRIT_OWNER, owner_id as i32);
}

// the same hit's knockback (event 9, right after), from the attacker's power. doubled for the call if the damage crit
#[skyline::hook(offset = 0x402cc0)]
unsafe extern "C" fn crit_knockback_hook(damage_module: *const u64, event: *mut u8) {
    if !is_crit_on() {
        return original!()(damage_module, event);
    }
    let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
    let (attacker_id, _, _) = crit_log(*(event.add(0x18) as *const *const u8));
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object())
    || !VarModule::is_flag((*foe).object(), vars::common::instance::CRIT_ROLLED)
    || VarModule::get_int((*foe).object(), vars::common::instance::CRIT_ATTACKER) as u32 != attacker_id
    || !sv_battle_object::is_active(attacker_id) {
        return original!()(damage_module, event);
    }
    let attacker = sv_battle_object::module_accessor(attacker_id);
    let power = AttackModule::power_mul_4th(attacker);
    AttackModule::set_power_mul_4th(attacker, power * CRIT_POWER_MUL);
    original!()(damage_module, event);
    AttackModule::set_power_mul_4th(attacker, power);
}

// a crit that hit plays his zoom and sound. one into a shield doesn't
unsafe fn crit_show(foe: &mut BattleObjectModuleAccessor) {
    if !VarModule::is_flag(foe.object(), vars::common::instance::CRIT_PENDING) {
        return;
    }
    VarModule::off_flag(foe.object(), vars::common::instance::CRIT_PENDING);
    let owner_id = VarModule::get_int(foe.object(), vars::common::instance::CRIT_OWNER) as u32;
    if !sv_battle_object::is_active(owner_id)
    || foe.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE]) {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    play_sound(owner, CRIT_SOUND);
    crit_cut_in(owner, foe);
}

// every frame, every fighter (opff.rs): a crit the collision hook missed shows
pub unsafe extern "C" fn crit_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_crit_on() || !boma.is_fighter() {
        return;
    }
    crit_show(boma);
}

// match start and training reset: nothing pending
unsafe extern "C" fn crit_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_crit_on() || !boma.is_fighter() {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::CRIT_PENDING);
    VarModule::off_flag(boma.object(), vars::common::instance::CRIT_ROLLED);
}

// claude code: aura mode, power a status sets on a hitbox after it's out (counters, charged
// projectiles) gets the Aura too
#[skyline::hook(replace = AttackModule::set_power)]
unsafe fn set_power_hook(boma: &mut BattleObjectModuleAccessor, id: i32, power: f32, arg4: bool) {
    let mul = power_mul(boma);
    original!()(boma, id, power * mul, arg4)
}

// claude code: aura mode, a projectile's size takes its Aura
#[skyline::hook(replace = PostureModule::set_scale)]
unsafe fn set_scale_hook(boma: &mut BattleObjectModuleAccessor, scale: f32, arg3: bool) {
    let mul = scale_mul(boma);
    original!()(boma, scale * mul, arg3)
}

// the game's match setup, once as each match loads, before its fighters exist. KOs, training resets and sudden
// death stay inside the match, so they keep its modes
#[skyline::hook(offset = 0x14e58f0)]
unsafe extern "C" fn match_setup_hook_divergence(scene: u64) -> u64 {
    config::reload();
    monado_hud_layout();
    original!()(scene)
}

// installs the mode hooks
pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(aura_fighter_start)
        .on_start(monado_fighter_start)
        .on_init(monado_fighter_start)
        .on_start(witch_fighter_start)
        .on_start(crit_fighter_start)
        .install();
    skyline::nro::add_hook(monado_nro_hook);
    smashline::Agent::new("weapon")
        .on_start(aura_weapon_start)
        .install();
    skyline::install_hooks!(
        match_setup_hook_divergence,
        set_power_hook,
        set_scale_hook,
        collision_hit_hook,
        crit_damage_hook,
        crit_knockback_hook
    );
}
