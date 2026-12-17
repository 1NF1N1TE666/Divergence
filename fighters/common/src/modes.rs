// claude code: modes, roster-wide systems a player turns on in config.toml ([modes], src/config.rs), picked
// again as each match loads (match_setup_hook_divergence). everything here is always installed.
// aura first, then monado arts, then witch time, then crit; the hooks they need call in here, and every call checks the mode's
// switch first, so with a mode off the game runs as if it weren't there
use super::*;
use mode_inputs::InputMode;
use std::convert::TryInto;

// claude code: aura mode, Lucario's Aura for everyone but Lucario, who keeps his own. worked out the way the game works out
// his: from percent, times Stock Aura, held between 0.6x and 1.8x (his vl.prc's param_aurapower, copied here since other
// fighters can't read it). stamina matches use damage taken. it multiplies:
// - damage: every hitbox of theirs and their articles' (function_hooks/attack.rs), and power a status sets later (set_power_hook)
// - projectiles: their size, from the first hitbox on (scale_projectile)
// - weapons that are part of the model: the bone they're on, read from the model itself (read_body, grow_weapons)
// - articles: pinned to the fighter, or around for long like Luma, by their fighter's Aura every frame (size_article)
// - the hitboxes and grab boxes on those (weapon_hitbox, tether_grab)
// - items: size and damage, by their owner's Aura (item_auras)
// - how far attacks and specials carry (move_farther)
unsafe fn is_aura_on() -> bool {
    config::modes().aura && !is_results_screen()
}

// true on the results screen. its fighters run their frames too, and the modes are only for the match
unsafe fn is_results_screen() -> bool {
    let manager = function_hooks::fighter_manager();
    !manager.is_null() && lua_bind::FighterManager::is_result_mode(manager)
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

// these stay around, so their size and damage follow their owner's Aura every frame (size_follower)
const FOLLOWERS: [i32; 3] = [0xE6, 0x9D, 0x8A]; // ROSETTA_TICO, PIKMIN_PIKMIN, WARIO_WARIOBIKE

// Arsene isn't shot at anyone, so he doesn't take his size at a hitbox
const NOT_PROJECTILES: [i32; 1] = [0x1EC]; // JACK_DOYLE

// the fighter with this object id. None if it's gone, or isn't a fighter
unsafe fn active_fighter(id: u32) -> Option<&'static mut BattleObjectModuleAccessor> {
    if id == *BATTLE_OBJECT_ID_INVALID as u32 || !sv_battle_object::is_active(id)
    || sv_battle_object::category(id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return None;
    }
    Some(&mut *sv_battle_object::module_accessor(id))
}

// an effect that follows a bone. 0 if it didn't spawn
unsafe fn follow_effect(boma: &mut BattleObjectModuleAccessor, effect: &str, joint: Hash40, pos: &Vector3f, rot: &Vector3f, size: f32) -> u32 {
    EffectModule::req_follow(boma, Hash40::new(effect), joint, pos, rot, size, false, 0, 0, 0, 0, 0, false, false) as u32
}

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
    let owner = active_fighter(boma.get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32)?;
    if is_aura_fighter(owner) { Some(owner) } else { None }
}

// a weapon's Aura, its owner's the first time it's asked for. not when it spawns: it doesn't know its owner
// yet there (the ID reads 0, which is player 1), so everyone's weapons took player 1's
unsafe fn weapon_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    // these stay around, so theirs is never kept
    if FOLLOWERS.contains(&boma.kind()) {
        return weapon_owner(boma).map_or(1.0, |owner| fighter_aura(owner));
    }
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
    if boma.is_fighter() {
        fighter_aura(boma)
    } else if is_aura_on() && boma.is_weapon() {
        weapon_aura(boma)
    } else {
        1.0
    }
}

// true for a weapon that can take its owner's Aura as a projectile
unsafe fn is_projectile(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_aura_on() && boma.is_weapon() && !FOLLOWERS.contains(&boma.kind()) && !NOT_PROJECTILES.contains(&boma.kind())
    && VarModule::has_var_module(boma.object())
}

// called as a weapon puts out a hitbox (attack.rs): the first time, its size takes its Aura. the scale
// is set back to itself, and the set_scale hook (below, scale_mul) does the multiplying. not while it's pinned to its
// fighter, where it has their Aura already (size_article)
pub unsafe fn scale_projectile(boma: &mut BattleObjectModuleAccessor) {
    if !is_projectile(boma)
    || VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED)
    || pinned_owner(boma).is_some()
    || weapon_aura(boma) == 1.0 {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
    PostureModule::set_scale(boma, PostureModule::base_scale(boma), false);
}

// claude code: a size that follows Aura: (the size without it, the size with it). a size other than the last one set
// came from the game, so it's the new one to multiply, and the multiplier never stacks
fn follow_size(now: f32, base: f32, set: f32, aura: f32) -> (f32, f32) {
    let base = if set == 0.0 || (now - set).abs() > 0.0001 { now } else { base };
    (base, base * aura)
}

// the followers' size, from their owner's Aura this frame. hitboxes go by the same scale
unsafe fn size_follower(boma: &mut BattleObjectModuleAccessor) {
    let object = boma.object();
    let now = PostureModule::base_scale(boma);
    let (base, size) = follow_size(
        now,
        VarModule::get_float(object, vars::common::instance::AURA_SIZE_BASE),
        VarModule::get_float(object, vars::common::instance::AURA_SIZE_SET),
        weapon_aura(boma)
    );
    if size != now {
        PostureModule::set_scale(boma, size, false);
    }
    VarModule::set_float(object, vars::common::instance::AURA_SIZE_BASE, base);
    VarModule::set_float(object, vars::common::instance::AURA_SIZE_SET, size);
}

// claude code: the items out: object id, size without Aura, size with it. items have no VarModule of their own
static mut ITEM_SIZES: Vec<(u32, f32, f32)> = Vec::new();

// every item's size and damage, by the Aura of the fighter who owns it (held, or the last to throw it), normal with
// no owner. each fighter's frame runs this; a second time in the same frame changes nothing
unsafe fn item_auras() {
    let Some(manager) = smash_rs::app::ItemManager::instance() else { return };
    let mut sizes = Vec::new();
    for index in 0..manager.get_num_of_active_item_all() {
        let item = manager.get_active_item(index as u64) as *mut smash::app::Item;
        if item.is_null() {
            continue;
        }
        let accessor = lua_bind::Item::item_module_accessor(item) as *mut ItemModuleAccessor;
        if accessor.is_null() {
            continue;
        }
        let boma = &mut (*accessor).battle_object_module_accessor;
        let aura = active_fighter(lua_bind::Item::owner_id(item) as u32).map_or(1.0, |owner| fighter_aura(owner));
        // a power slot, not the ATTACK hook: items' scripts are Lua, and the game's Lua ATTACK doesn't go through the
        // function that hook replaces. the slot is Shulk's, so no item uses it, and knockback reads it too
        AttackModule::set_power_mul_5th(boma, aura);
        let id = boma.battle_object_id;
        let now = PostureModule::base_scale(boma);
        let (_, base, set) = ITEM_SIZES.iter().find(|size| size.0 == id).copied().unwrap_or((id, now, 0.0));
        let (base, size) = follow_size(now, base, set, aura);
        if size != now {
            PostureModule::set_scale(boma, size, false);
        }
        sizes.push((id, base, size));
    }
    ITEM_SIZES = sizes;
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

// the body parts a fighter has, for effects that go on them (the aura, the art glows), worked out once from the model
// (body_model). every skeleton has a hip
const BODY_SWORD: i32 = 1;
const BODY_HANDS: i32 = 2;
const BODY_FEET: i32 = 4;
const BODY_WAIST: i32 = 8;
const BODY_HIP: i32 = 16;
// an effect whose part is missing goes on the next one the fighter has
const BODY_CHAIN: [i32; 5] = [BODY_SWORD, BODY_HANDS, BODY_FEET, BODY_WAIST, BODY_HIP];

// how many costumes the game has for each fighter. the ones past them only exist in mods
const GAME_COSTUMES: i32 = 8;

// a file in a costume's folder, or the same file from another costume of that mod: movesets keep one copy and share it
// across their slots (config.json's share-to-added)
fn shared_file(costume: &std::path::Path, file: &str) -> Option<std::path::PathBuf> {
    let own = costume.join(file);
    if own.exists() {
        return Some(own);
    }
    config::entries(costume.parent()?).map(|other| other.path().join(file)).find(|path| path.exists())
}

// the model a mod has for a costume. one of the game's own costumes only counts with a model of its own
fn costume_model(body: &std::path::Path, color: i32) -> Option<std::path::PathBuf> {
    let costume = body.join(format!("c{:02}", color));
    if !costume.exists() || (color < GAME_COSTUMES && !costume.join("model.numshb").exists()) {
        return None;
    }
    shared_file(&costume, "model.numshb")
}

// the model a mod folder has for this fighter's costume, found by the fighter's own name
unsafe fn modded_model(boma: &mut BattleObjectModuleAccessor) -> Option<std::path::PathBuf> {
    let agent = boma.object().agent_kind_hash.hash;
    let color = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    config::entries("sd:/ultimate/mods")
        .filter(|folder| !folder.file_name().to_string_lossy().starts_with('.'))
        .flat_map(|folder| config::entries(folder.path().join("fighter")))
        .filter(|fighter| hash40(&format!("fighter_kind_{}", fighter.file_name().to_string_lossy())) == agent)
        .find_map(|fighter| costume_model(&fighter.path().join("model/body"), color))
}

// claude code: one of the game's own files, read through ARCropolis (its arcrop_load_file, looked up by name so the plugin
// still loads without it). None if it can't be read or there's no memory for it
unsafe fn game_file(path: &str) -> Option<Vec<u8>> {
    type FileSize = extern "C" fn(u64, &mut usize) -> bool;
    type LoadFile = extern "C" fn(u64, *mut u8, usize, &mut usize) -> bool;
    let mut size_address: usize = 0;
    let mut load_address: usize = 0;
    skyline::nn::ro::LookupSymbol(&mut size_address, "arcrop_get_decompressed_size\0".as_ptr() as _);
    skyline::nn::ro::LookupSymbol(&mut load_address, "arcrop_load_file\0".as_ptr() as _);
    if size_address == 0 || load_address == 0 {
        return None;
    }
    let file_size: FileSize = std::mem::transmute(size_address);
    let load_file: LoadFile = std::mem::transmute(load_address);
    let mut size = 0;
    if !file_size(hash40(path), &mut size) || size == 0 {
        return None;
    }
    let mut data: Vec<u8> = Vec::new();
    data.try_reserve_exact(size).ok()?;
    data.resize(size, 0);
    let mut read = 0;
    if !load_file(hash40(path), data.as_mut_ptr(), size, &mut read) {
        return None;
    }
    Some(data)
}

// the game's table of fighter names by kind (smashline reads the same one)
const FIGHTER_NAMES: usize = 0x4f81e20;
const FIGHTER_NAME_COUNT: i32 = 118;

// a fighter's name in the game's files
unsafe fn fighter_name(kind: i32) -> Option<&'static str> {
    if !(0..FIGHTER_NAME_COUNT).contains(&kind) {
        return None;
    }
    let names = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize + FIGHTER_NAMES;
    std::ffi::CStr::from_ptr(*(names as *const *const u8).add(kind as usize) as _).to_str().ok()
}

// the model and skeleton this fighter's costume uses: a mod's, or else the game's own. added skins often leave the
// skeleton out
unsafe fn open_model(boma: &mut BattleObjectModuleAccessor) -> Option<(SsbhFile, Vec<u8>)> {
    let name = fighter_name(boma.kind());
    let color = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    let from_game = |file: &str| game_file(&format!("fighter/{}/model/body/c{:02}/{}", name?, color, file));
    if let Some(model) = modded_model(boma) {
        let skeleton = model.parent()
            .and_then(|costume| shared_file(costume, "model.nusktb"))
            .and_then(|path| std::fs::read(path).ok())
            .filter(|skeleton| !skeleton.is_empty())
            .or_else(|| from_game("model.nusktb"))
            .unwrap_or_default();
        return Some((SsbhFile::new(std::fs::File::open(model).ok()?), skeleton));
    }
    Some((SsbhFile::new(std::io::Cursor::new(from_game("model.numshb")?)), from_game("model.nusktb")?))
}

trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

// claude code: reads model files (SSBH) in pieces of 64 KB, so a modded 15 MB model is never whole in memory.
// pointers in them count from where they're written, and an array is a pointer and a count
struct SsbhFile {
    file: Box<dyn ReadSeek>,
    pieces: std::collections::HashMap<u64, Vec<u8>>
}

impl SsbhFile {
    const PIECE: u64 = 0x10000;
    const MAX_PIECES: usize = 32;

    fn new(file: impl ReadSeek + 'static) -> Self {
        Self { file: Box::new(file), pieces: Default::default() }
    }

    fn bytes<const N: usize>(&mut self, offset: u64) -> Option<[u8; N]> {
        use std::io::{Read, Seek, SeekFrom};
        let mut out = [0; N];
        for (i, byte) in out.iter_mut().enumerate() {
            let at = offset.checked_add(i as u64)?;
            let piece = at / Self::PIECE;
            if !self.pieces.contains_key(&piece) {
                if self.pieces.len() >= Self::MAX_PIECES {
                    self.pieces.clear();
                }
                let mut data = Vec::new();
                self.file.seek(SeekFrom::Start(piece * Self::PIECE)).ok()?;
                (&mut self.file).take(Self::PIECE).read_to_end(&mut data).ok()?;
                self.pieces.insert(piece, data);
            }
            *byte = *self.pieces.get(&piece)?.get((at % Self::PIECE) as usize)?;
        }
        Some(out)
    }

    fn u16(&mut self, offset: u64) -> Option<u16> { self.bytes(offset).map(u16::from_le_bytes) }
    fn u32(&mut self, offset: u64) -> Option<u32> { self.bytes(offset).map(u32::from_le_bytes) }
    fn u64(&mut self, offset: u64) -> Option<u64> { self.bytes(offset).map(u64::from_le_bytes) }
    fn f32(&mut self, offset: u64) -> Option<f32> { self.bytes(offset).map(f32::from_le_bytes) }

    fn pointer(&mut self, offset: u64) -> Option<u64> {
        self.u64(offset)?.checked_add(offset)
    }

    fn array(&mut self, offset: u64) -> Option<(u64, u64)> {
        Some((self.pointer(offset)?, self.u64(offset + 8)?))
    }

    // a name, lower case
    fn name(&mut self, offset: u64) -> Option<String> {
        let mut at = self.pointer(offset)?;
        let mut name = String::new();
        if at == offset {
            return Some(name);
        }
        loop {
            let [byte] = self.bytes::<1>(at)?;
            if byte == 0 || name.len() > 64 {
                return Some(name);
            }
            name.push(byte.to_ascii_lowercase() as char);
            at += 1;
        }
    }
}

// a skeleton file: each bone's name, the bone it hangs from (-1 = none), and its matrix (from the bone's space to the
// model's) and the inverse of that
#[derive(Default)]
struct Skeleton {
    names: Vec<String>,
    parents: Vec<i16>,
    matrices: Vec<[f32; 16]>,
    inverses: Vec<[f32; 16]>
}

impl Skeleton {
    fn read(data: Vec<u8>) -> Option<Self> {
        let mut file = SsbhFile::new(std::io::Cursor::new(data));
        let (entries, count) = file.array(0x18)?;
        let (matrices, inverses) = (file.pointer(0x28)?, file.pointer(0x38)?);
        let mut skeleton = Self::default();
        for i in 0..count.min(0x1000) {
            skeleton.names.push(file.name(entries + i * 0x10)?);
            skeleton.parents.push(file.u16(entries + i * 0x10 + 0xA)? as i16);
            let mut matrix = [0.0; 16];
            let mut inverse = [0.0; 16];
            for j in 0..16 {
                matrix[j] = file.f32(matrices + i * 0x40 + j as u64 * 4)?;
                inverse[j] = file.f32(inverses + i * 0x40 + j as u64 * 4)?;
            }
            skeleton.matrices.push(matrix);
            skeleton.inverses.push(inverse);
        }
        Some(skeleton)
    }

    fn has(&self, bone: &str) -> bool {
        self.index(bone).is_some()
    }

    fn index(&self, bone: &str) -> Option<usize> {
        self.names.iter().position(|name| name == bone)
    }

    // a bone and every bone under it
    fn tree(&self, bone: &str) -> Vec<String> {
        let Some(root) = self.index(bone) else { return Vec::new() };
        let is_under = |index: usize| {
            let mut at = index;
            for _ in 0..self.names.len() {
                if at == root {
                    return true;
                }
                match self.parents.get(at) {
                    Some(parent) if *parent >= 0 => at = *parent as usize,
                    _ => return false
                }
            }
            false
        };
        (0..self.names.len()).filter(|index| is_under(*index)).map(|index| self.names[index].clone()).collect()
    }
}

// one piece of a model: where its vertices are, the bone it's on as a whole (empty if none), and the bones its
// vertices follow (name, where the weights are, how many)
struct Mesh {
    parent: String,
    positions: u64,
    stride: u64,
    vertex_count: u64,
    bones: Vec<(String, u64, u64)>
}

// every piece of a model. numshb version 1.10, the one the game's and the modding tools' models use
fn read_meshes(file: &mut SsbhFile) -> Option<Vec<Mesh>> {
    if (file.u16(0x14)?, file.u16(0x16)?) != (1, 10) {
        return None;
    }
    let (objects, object_count) = file.array(0x88)?;
    let (buffers, _) = file.array(0xB0)?;
    let (riggings, rigging_count) = file.array(0xD0)?;
    // the first vertex buffer holds the positions
    let positions = file.pointer(buffers)?;
    let mut rigs = Vec::new();
    for i in 0..rigging_count.min(0x1000) {
        let rigging = riggings + i * 0x28;
        let key = (file.name(rigging)?, file.u64(rigging + 8)?);
        let (bones, bone_count) = file.array(rigging + 0x18)?;
        let mut followed = Vec::new();
        for j in 0..bone_count.min(0x1000) {
            let bone = bones + j * 0x18;
            let (weights, size) = file.array(bone + 8)?;
            followed.push((file.name(bone)?, weights, size / 6));
        }
        rigs.push((key, followed));
    }
    let mut meshes = Vec::new();
    for i in 0..object_count.min(0x1000) {
        let object = objects + i * 0xD0;
        let key = (file.name(object)?, file.u64(object + 8)?);
        meshes.push(Mesh {
            parent: file.name(object + 0x10)?,
            positions: positions + file.u32(object + 0x24)? as u64,
            stride: file.u32(object + 0x34)? as u64,
            vertex_count: file.u32(object + 0x18)? as u64,
            bones: rigs.iter().filter(|(rig, _)| *rig == key).flat_map(|(_, followed)| followed.iter().cloned()).collect()
        });
    }
    Some(meshes)
}

// a point through a matrix of a skeleton file
fn through(point: [f32; 3], matrix: &[f32; 16]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = point[0] * matrix[i] + point[1] * matrix[4 + i] + point[2] * matrix[8 + i] + matrix[12 + i];
    }
    out
}

// claude code: the middle of a weapon, from its bone: halfway to the farthest the vertices on that bone (or one under it) reach,
// along the way they reach the most. None if nothing in the model follows it
fn weapon_middle(file: &mut SsbhFile, meshes: &[Mesh], skeleton: &Skeleton, bone: &str) -> Option<[f32; 3]> {
    let inverse = skeleton.inverses[skeleton.index(bone)?];
    let tree = skeleton.tree(bone);
    let mut reach = [0.0f32; 3];
    for mesh in meshes {
        let mut vertices: Vec<u64> = Vec::new();
        // a mesh on one bone as a whole is in that bone's space, any other in the model's
        let parent = if tree.contains(&mesh.parent) { skeleton.index(&mesh.parent) } else { None };
        if parent.is_some() {
            vertices.extend(0..mesh.vertex_count);
        }
        // the vertices that mostly follow the bone
        for (_, weights, count) in mesh.bones.iter().filter(|followed| tree.contains(&followed.0)) {
            for i in 0..*count {
                let at = *weights + i * 6;
                if file.f32(at + 2)? >= 0.5 {
                    vertices.push(file.u16(at)? as u64);
                }
            }
        }
        for vertex in vertices {
            let at = mesh.positions + vertex * mesh.stride;
            let mut pos = [file.f32(at)?, file.f32(at + 4)?, file.f32(at + 8)?];
            if let Some(parent) = parent {
                pos = through(pos, &skeleton.matrices[parent]);
            }
            for (axis, value) in through(pos, &inverse).iter().copied().enumerate() {
                if value.abs() > reach[axis].abs() {
                    reach[axis] = value;
                }
            }
        }
    }
    let longest = (0..3).fold(0, |best, axis| if reach[axis].abs() > reach[best].abs() { axis } else { best });
    if reach[longest] == 0.0 {
        return None;
    }
    let mut middle = [0.0; 3];
    middle[longest] = reach[longest] / 2.0;
    Some(middle)
}

// what a model says about its fighter: its body parts (BODY_*), the bones its weapons are on, those and every bone under
// them, and the blade effects go on (its bone, and its middle from there)
#[derive(Default)]
struct BodyModel {
    bones: i32,
    weapons: Vec<u64>,
    weapon_tree: Vec<u64>,
    blade: Option<(u64, [f32; 3])>
}

// claude code: a weapon is whatever the model has on a bone named like one, or on the bones that hold things (haver, havel).
// the same search for the game's fighters and custom movesets: on the game's own models it finds each sword, plus hammers,
// bats, staffs and the like. a sheath or a sword on the back doesn't count
const WEAPON_WORDS: [&str; 11] = ["sword", "katana", "saber", "knife", "blade", "hammer", "stick", "spear", "axe", "staff", "wand"];
const NOT_WEAPON_WORDS: [&str; 5] = ["back", "strap", "holder", "sheath", "case"];

// true for a bone named like a weapon
fn is_weapon_name(name: &str) -> bool {
    WEAPON_WORDS.iter().any(|word| name.contains(word)) && !NOT_WEAPON_WORDS.iter().any(|word| name.contains(word))
}

// reads a model and its skeleton. an empty skeleton still gives the hands and feet, and the waist everyone but R.O.B. has
fn read_body(file: &mut SsbhFile, skeleton: Vec<u8>) -> Option<BodyModel> {
    let meshes = read_meshes(file)?;
    let skeleton = Skeleton::read(skeleton).unwrap_or_default();
    // a model with no hands never names a hand
    let mut bones = BODY_HIP;
    for mesh in meshes.iter() {
        for name in mesh.bones.iter().map(|followed| followed.0.as_str()).chain(std::iter::once(mesh.parent.as_str())) {
            if name == "handl" || name == "handr" || name.contains("finger") || name.contains("wrist") {
                bones |= BODY_HANDS;
            } else if name == "footl" || name == "footr" || name.contains("ankle") {
                bones |= BODY_FEET;
            }
        }
    }
    if skeleton.names.is_empty() {
        return Some(BodyModel { bones: bones | BODY_WAIST, ..Default::default() });
    }
    // a hand or foot under another name can't be followed. R.O.B.'s skeleton has no waist, and its hands are havel and haver
    let hands = if skeleton.has("waist") { ["handl", "handr"] } else { ["havel", "haver"] };
    if !hands.iter().all(|bone| skeleton.has(bone)) {
        bones &= !BODY_HANDS;
    }
    if !(skeleton.has("footl") && skeleton.has("footr")) {
        bones &= !BODY_FEET;
    }
    if skeleton.has("waist") {
        bones |= BODY_WAIST;
    }

    let named = skeleton.names.iter().map(|name| name.as_str()).filter(|name| is_weapon_name(name));
    let mut found: Vec<(&str, [f32; 3])> = Vec::new();
    let mut weapon_tree: Vec<String> = Vec::new();
    for bone in named.chain(["haver", "havel"].iter().copied()) {
        // a weapon inside another is the same one, and would grow twice
        let tree = skeleton.tree(bone);
        if weapon_tree.iter().any(|known| known == bone) || found.iter().any(|(weapon, _)| tree.iter().any(|name| name == weapon)) {
            continue;
        }
        if let Some(middle) = weapon_middle(file, &meshes, &skeleton, bone) {
            found.push((bone, middle));
            weapon_tree.extend(tree);
        }
    }
    // effects go on the longest, the first one if they're alike
    let mut blade = None;
    let mut longest = 0.0;
    for (bone, middle) in found.iter() {
        let length = middle.iter().fold(0.0f32, |most, value| most.max(value.abs()));
        if length > longest + 0.1 {
            longest = length;
            blade = Some((hash40(bone), *middle));
        }
    }
    if blade.is_some() {
        bones |= BODY_SWORD;
    }
    Some(BodyModel {
        bones,
        weapons: found.iter().map(|(bone, _)| hash40(bone)).collect(),
        weapon_tree: weapon_tree.iter().map(|bone| hash40(bone)).collect(),
        blade
    })
}

// claude code: every model read so far, by fighter, costume and whether it's a custom moveset. the files don't change
// while the game runs, so each is read once
static mut BODY_MODELS: Vec<((u64, i32, bool), &'static BodyModel)> = Vec::new();

// what a fighter's model says. their place in BODY_MODELS is kept in BODY_MODEL for the match
unsafe fn body_model(boma: &mut BattleObjectModuleAccessor) -> &'static BodyModel {
    let place = VarModule::get_int(boma.object(), vars::common::instance::BODY_MODEL);
    if place > 0 {
        return BODY_MODELS[place as usize - 1].1;
    }
    let is_custom = config::is_custom_fighter(boma);
    let key = (boma.object().agent_kind_hash.hash, boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR), is_custom);
    let place = match BODY_MODELS.iter().position(|(seen, _)| *seen == key) {
        Some(place) => place,
        None => {
            let model = find_body(boma, is_custom);
            BODY_MODELS.push((key, Box::leak(Box::new(model))));
            BODY_MODELS.len() - 1
        }
    };
    VarModule::set_int(boma.object(), vars::common::instance::BODY_MODEL, place as i32 + 1);
    BODY_MODELS[place].1
}

// reads a fighter's model, then adds the few things the game's own models don't say about their fighters
unsafe fn find_body(boma: &mut BattleObjectModuleAccessor, is_custom: bool) -> BodyModel {
    let kind = boma.kind();
    let read = open_model(boma).and_then(|(mut file, skeleton)| read_body(&mut file, skeleton));
    if read.is_none() {
        crate::log(&format!("[Divergence] aura: couldn't read the model of fighter kind {:#x}, costume {}", kind, boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR)));
    }
    let mut model = read.unwrap_or(BodyModel { bones: BODY_HANDS | BODY_FEET | BODY_WAIST | BODY_HIP, ..Default::default() });
    if is_custom {
        return model;
    }
    if kind == *FIGHTER_KIND_PICKEL {
        // his blocky model names no hand or foot, but his skeleton has them
        model.bones |= BODY_HANDS | BODY_FEET;
    } else if kind == *FIGHTER_KIND_EFLAME || kind == *FIGHTER_KIND_ELIGHT {
        // their sword is an article, always in hand
        model.bones |= BODY_SWORD;
        model.blade = Some((hash40("sword1"), [if kind == *FIGHTER_KIND_EFLAME { 5.7 } else { 5.4 }, 0.0, 0.0]));
    } else if kind == *FIGHTER_KIND_MIISWORDSMAN && model.weapons.is_empty() {
        // a Mii's model may not be in the usual place
        model.bones |= BODY_SWORD;
        model.weapons.push(hash40("haver"));
        model.weapon_tree.push(hash40("haver"));
        model.blade = Some((hash40("haver"), [0.0, 4.9, 0.0]));
    } else if [
        *FIGHTER_KIND_NESS, *FIGHTER_KIND_LUCAS, *FIGHTER_KIND_PEACH, *FIGHTER_KIND_DAISY, *FIGHTER_KIND_DIDDY, *FIGHTER_KIND_MURABITO,
        *FIGHTER_KIND_SHIZUE, *FIGHTER_KIND_GAMEWATCH, *FIGHTER_KIND_SZEROSUIT, *FIGHTER_KIND_BAYONETTA
    ].contains(&kind) {
        // theirs only show in some moves, so effects go on the hands
        model.bones &= !BODY_SWORD;
    }
    model
}

// where an effect meant for a body part goes: the bones (0 = no second one) and the spot from there. a part the
// fighter doesn't have hands it down BODY_CHAIN
unsafe fn body_spot(boma: &mut BattleObjectModuleAccessor, part: i32) -> ([u64; 2], Vector3f) {
    let model = body_model(boma);
    let found = BODY_CHAIN.iter().copied().skip_while(|link| *link != part).find(|link| model.bones & *link != 0).unwrap_or(BODY_HIP);
    if let (BODY_SWORD, Some((joint, [x, y, z]))) = (found, model.blade) {
        return ([joint, 0], Vector3f::new(x, y, z));
    }
    let joints = match found {
        // R.O.B.'s, the only skeleton with no waist
        BODY_HANDS if model.bones & BODY_WAIST == 0 => [hash40("havel"), hash40("haver")],
        BODY_HANDS => [hash40("handl"), hash40("handr")],
        BODY_FEET => [hash40("footl"), hash40("footr")],
        BODY_WAIST => [hash40("waist"), 0],
        _ => [hash40("hip"), 0]
    };
    (joints, Vector3f::zero())
}

// hdr: a sword's size is its bone's scale, set every frame (sword_length, fighters/chrom/src/opff.rs and others)
unsafe fn grow_weapons(boma: &mut BattleObjectModuleAccessor, aura: f32) {
    for joint in body_model(boma).weapons.iter() {
        ModelModule::set_joint_scale(boma, Hash40::new_raw(*joint), &Vector3f::new(aura, aura, aura));
    }
}

// the fighter an article is pinned to, if that's who it belongs to. the followers have their own size
unsafe fn pinned_owner(boma: &mut BattleObjectModuleAccessor) -> Option<&'static mut BattleObjectModuleAccessor> {
    if !boma.is_weapon() || FOLLOWERS.contains(&boma.kind()) || !LinkModule::is_model_constraint(boma) {
        return None;
    }
    let owner = weapon_owner(boma)?;
    let target = LinkModule::get_parent_object_id(boma, LinkModule::get_model_constraint_no(boma) as i32) as u32;
    // stuck on a foe, or on another article
    if sv_battle_object::is_active(target) && target != owner.object().battle_object_id {
        return None;
    }
    Some(owner)
}

// claude code: the size an article's own animation gives a bone this frame (0.01 hides a prop), from its pose: the game's joint_local_tra
// (0x49c780) reads the same entry, where the size comes after the place and rotation. None if it has no motion
unsafe fn animated_size(boma: &mut BattleObjectModuleAccessor, joint: u64) -> Option<[f32; 3]> {
    const MOTION_MODULE: usize = 0x4f70900;
    const POSE_ENTRY: usize = 0x2c;
    const POSE_SIZE: usize = 0x1c;
    // one of an object's functions, by its place in the vtable
    unsafe fn method(object: usize, place: usize) -> usize {
        *((*(object as *const usize) + place) as *const usize)
    }
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let motion = *((boma as *mut BattleObjectModuleAccessor as usize + 0x88) as *const usize);
    if motion == 0 || *(motion as *const usize) != text + MOTION_MODULE || *((motion + 0x10) as *const usize) == 0 {
        return None;
    }
    // brings the pose up to date
    let mut place = Vector3f::zero();
    MotionModule::joint_local_tra(boma, Hash40::new_raw(joint), false, &mut place);

    let find_joint: extern "C" fn(usize, u64, u32) -> u32 = std::mem::transmute(method(motion, 0x648));
    let index = find_joint(motion, joint, 0) as usize;
    let skeleton = *((*((motion + 0x10) as *const usize) + 0x10) as *const usize);
    let get_pose: extern "C" fn(usize, u32) -> usize = std::mem::transmute(method(skeleton, 0x38));
    let pose = get_pose(skeleton, 0);
    let get_holder: extern "C" fn(usize) -> usize = std::mem::transmute(method(pose, 0x18));
    let buffer = **((get_holder(pose) + 8) as *const *const usize);
    let get_entries: extern "C" fn(usize) -> usize = std::mem::transmute(method(pose, 0x58));
    let entries = get_entries(pose);
    let finish: extern "C" fn(usize) = std::mem::transmute(method(buffer, 0x10));
    finish(buffer);
    Some(*((entries + index * POSE_ENTRY + POSE_SIZE) as *const [f32; 3]))
}

// how many bones a fighter can have articles pinned to at once
const HELD_SLOTS: i32 = 3;

// claude code: an article tells its fighter which bone it's on (HELD_JOINT), good for two frames, so the fighter's hitboxes know
unsafe fn note_held(owner: &mut BattleObjectModuleAccessor, joint: u64) {
    let mut free = None;
    for slot in 0..HELD_SLOTS {
        if VarModule::get_int(owner.object(), vars::common::instance::HELD_FRAME + slot) <= 0 {
            free = free.or(Some(slot));
        } else if VarModule::get_int64(owner.object(), vars::common::instance::HELD_JOINT + slot) == joint {
            free = Some(slot);
            break;
        }
    }
    if let Some(slot) = free {
        VarModule::set_int64(owner.object(), vars::common::instance::HELD_JOINT + slot, joint);
        VarModule::set_int(owner.object(), vars::common::instance::HELD_FRAME + slot, 2);
    }
}

// the bones a fighter has articles pinned to now
unsafe fn held_joints(boma: &mut BattleObjectModuleAccessor) -> Vec<u64> {
    let mut joints = Vec::new();
    for slot in 0..HELD_SLOTS {
        if VarModule::get_int(boma.object(), vars::common::instance::HELD_FRAME + slot) > 0 {
            joints.push(VarModule::get_int64(boma.object(), vars::common::instance::HELD_JOINT + slot));
        }
    }
    joints
}

// claude code: the articles out: object id, and true once it has been seen active. a status line only runs on an article that has
// statuses, and Inkling's brush, blaster and slosher and many of the Animal Crossing props have none, so their fighter sizes them
static mut ARTICLES: Vec<(u32, bool)> = Vec::new();

// sizes every article of one fighter, and forgets the ones gone
unsafe fn size_articles(owner: &mut BattleObjectModuleAccessor) {
    let owner_id = owner.battle_object_id;
    let mut articles = Vec::new();
    for (id, was_active) in ARTICLES.iter().copied() {
        if !sv_battle_object::is_active(id) {
            if !was_active {
                articles.push((id, false));
            }
            continue;
        }
        articles.push((id, true));
        let boma = &mut *sv_battle_object::module_accessor(id);
        if boma.get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32 == owner_id {
            size_article(boma);
        }
    }
    ARTICLES = articles;
}

// an article with statuses sizes itself too, after its own status, so its pose is this frame's
unsafe extern "C" fn aura_article_frame(weapon: &mut L2CWeaponCommon) {
    size_article(&mut *weapon.module_accessor);
}

// claude code: an article pinned to its fighter's model is as big as their Aura, from where it's pinned. one let go is a projectile
// from then on (scale_projectile), and one caught again gives that size up.
// the game has a size for a pin (CONSTRAINT_FLAG_OFFSET_SCALE), but only on one that copies the hand's whole matrix
// (CONSTRAINT_FLAG_MTX). most copy just its place and rotation, so those are switched over without the hand's size, and the
// size they had comes along: their own, times their animation's
unsafe fn size_article(boma: &mut BattleObjectModuleAccessor) {
    if !is_aura_on() || !VarModule::has_var_module(boma.object()) {
        return;
    }
    if FOLLOWERS.contains(&boma.kind()) {
        size_follower(boma);
        return;
    }
    let scale_flag = *CONSTRAINT_FLAG_OFFSET_SCALE as u32;
    let is_grown = VarModule::is_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
    let Some(owner) = pinned_owner(boma) else {
        if is_grown {
            VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
            LinkModule::off_model_constraint_flag(boma, scale_flag);
        }
        VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
        return;
    };
    if VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED) {
        let size = PostureModule::base_scale(boma) / weapon_aura(boma);
        VarModule::off_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
        PostureModule::set_scale(boma, size, false);
    }
    // its Aura is its fighter's now, until it's let go
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, 0.0);

    let joint = LinkModule::get_model_constraint_target_joint(boma);
    if [hash40("top"), hash40("trans")].contains(&joint) {
        // pinned to the whole fighter, not held: Inkling's squid, Final Smash vehicles
        return;
    }
    note_held(owner, joint);
    let flags = LinkModule::get_model_constraint_flag(boma) as u32;
    if flags & scale_flag != 0 && !is_grown {
        // the game scales this one itself
        return;
    }
    let mtx = *CONSTRAINT_FLAG_MTX as u32;
    let no_scale = *CONSTRAINT_FLAG_MTX_NO_SCALE as u32;
    let mut new_flags = flags | scale_flag;
    let mut size = [fighter_aura(owner); 3];
    if flags & mtx == 0 || VarModule::is_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX) {
        let place_and_rot = (*CONSTRAINT_FLAG_POSITION | *CONSTRAINT_FLAG_ORIENTATION) as u32;
        if flags & place_and_rot != place_and_rot || flags & *CONSTRAINT_FLAG_SET_MATRIX as u32 != 0 {
            return;
        }
        let own_joint = LinkModule::get_model_constraint_joint(boma);
        // with no motion, nothing resizes it
        let animated = animated_size(boma, own_joint).unwrap_or([1.0; 3]);
        let own = PostureModule::scale(boma) * ModelModule::scale(boma);
        for (size, animated) in size.iter_mut().zip(animated) {
            *size *= own * animated;
        }
        new_flags |= mtx | no_scale;
        VarModule::on_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
    } else if flags & no_scale == 0 && body_model(owner).weapon_tree.contains(&joint) {
        // on a body weapon's bone, it takes that bone's size already
        size = [1.0; 3];
    }
    // setting the flags replaces them all
    LinkModule::set_model_constraint_flag(boma, new_flags);
    LinkModule::set_constraint_scale_offset(boma, &Vector3f::new(size[0], size[1], size[2]));
    VarModule::on_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
}

// a spot in the world, from a bone and an offset in its space
unsafe fn joint_spot(boma: &mut BattleObjectModuleAccessor, joint: u64, offset: [f32; 3]) -> [f32; 3] {
    let mut pos = Vector3f::zero();
    ModelModule::joint_global_position_with_offset(boma, Hash40::new_raw(joint), &Vector3f::new(offset[0], offset[1], offset[2]), &mut pos, false);
    [pos.x, pos.y, pos.z]
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// claude code: where one bone is in another bone's space, read from that bone's place and one unit each way. None if it's flattened
unsafe fn spot_from(boma: &mut BattleObjectModuleAccessor, joint: u64, bone: u64) -> Option<[f32; 3]> {
    let origin = joint_spot(boma, bone, [0.0; 3]);
    let away = minus(joint_spot(boma, joint, [0.0; 3]), origin);
    let mut spot = [0.0; 3];
    for i in 0..3 {
        let mut unit = [0.0; 3];
        unit[i] = 1.0;
        let way = minus(joint_spot(boma, bone, unit), origin);
        if dot(way, way) < 0.0001 {
            return None;
        }
        spot[i] = dot(away, way) / dot(way, way);
    }
    Some(spot)
}

// claude code: a point moves away from a center by the Aura share of how far it is past the arm
fn grow_out(point: [f32; 3], center: [f32; 3], arm: f32, aura: f32) -> [f32; 3] {
    let away = minus(point, center);
    let reach = dot(away, away).sqrt();
    if reach <= arm || reach < 0.0001 {
        return point;
    }
    let push = (reach - arm) * (aura - 1.0) / reach;
    [point[0] + away[0] * push, point[1] + away[1] * push, point[2] + away[2] * push]
}

// claude code: how a fighter's hitbox grows with their weapon: the (center, arm) for grow_out, in its bone's space.
// None if it isn't the weapon's
// - on the weapon's bone, or one an article is pinned to: from that bone
// - on the hand around the weapon (haver with sword1 in it): from the grip
// - anywhere else its bone can't say: most swings are on top, like kicks. so only one the game marks as a weapon's
//   (is_marked), out from the chest, past the arm that holds the weapon
unsafe fn weapon_growth(boma: &mut BattleObjectModuleAccessor, bone: u64, is_marked: bool) -> Option<([f32; 3], f32)> {
    const GRIP_REACH: f32 = 3.0;
    let model = body_model(boma);
    let held = held_joints(boma);
    if model.weapon_tree.contains(&bone) || (held.contains(&bone) && bone != hash40("top")) {
        return Some(([0.0; 3], 0.0));
    }
    let weapons: Vec<u64> = held.iter().chain(model.weapons.iter()).copied().collect();
    if bone == hash40("haver") || bone == hash40("havel") {
        for weapon in weapons.iter() {
            if let Some(grip) = spot_from(boma, *weapon, bone) {
                if dot(grip, grip).sqrt() <= GRIP_REACH {
                    return Some((grip, 0.0));
                }
            }
        }
    }
    if !is_marked {
        return None;
    }
    let grip = spot_from(boma, *weapons.first()?, bone)?;
    let chest = spot_from(boma, hash40("bust"), bone)?;
    let arm = minus(grip, chest);
    Some((chest, dot(arm, arm).sqrt()))
}

// grows one hitbox or grab box: its size, its place, and its far end if it's a capsule. size and points are where those
// sit in its script call's params
unsafe fn grow_box(params: &mut Vec<L2CValue>, size: usize, points: [usize; 2], growth: ([f32; 3], f32), aura: f32) {
    let (center, arm) = growth;
    let grown = params[size].get_f32() * aura;
    params[size] = L2CValue::new_num(grown);
    for first in points.iter().copied() {
        if (first..first + 3).any(|i| params[i].val_type == L2CValueType::Void) {
            continue;
        }
        let point = [params[first].get_f32(), params[first + 1].get_f32(), params[first + 2].get_f32()];
        for (i, value) in grow_out(point, center, arm, aura).iter().copied().enumerate() {
            params[first + i] = L2CValue::new_num(value);
        }
    }
}

// called as a hitbox comes out (attack.rs): the game leaves a bone's scale out of hitboxes, so a weapon's take its size
// here, the fighter's and a pinned article's own
pub unsafe fn weapon_hitbox(boma: &mut BattleObjectModuleAccessor, params: &mut Vec<L2CValue>) {
    if !is_aura_on() {
        return;
    }
    let (growth, aura) = if boma.is_fighter() {
        let region = params[35].get_i32();
        let is_weapon = [*ATTACK_REGION_SWORD, *ATTACK_REGION_HAMMER, *ATTACK_REGION_BAT, *ATTACK_REGION_PARASOL, *ATTACK_REGION_WHIP].contains(&region);
        // an object is only a weapon with an article out
        let is_object = region == *ATTACK_REGION_OBJECT && !held_joints(boma).is_empty();
        let bone = params[2].get_hash().hash;
        (weapon_growth(boma, bone, is_weapon || is_object), fighter_aura(boma))
    } else if let Some(owner) = pinned_owner(boma) {
        (Some(([0.0; 3], 0.0)), fighter_aura(owner))
    } else {
        return;
    };
    if let Some(growth) = growth {
        if aura != 1.0 {
            grow_box(params, 8, [9, 12], growth, aura);
        }
    }
}

// true if a fighter's grab boxes are a tether's: they have an article out. Pyra and Mythra always do, their sword
pub unsafe fn is_tether_grab(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_aura_on() && boma.is_fighter()
    && ![*FIGHTER_KIND_EFLAME, *FIGHTER_KIND_ELIGHT].contains(&boma.kind())
    && !held_joints(boma).is_empty()
}

// called as a tether's grab box comes out (attack.rs): it takes the tether's size
pub unsafe fn tether_grab(boma: &mut BattleObjectModuleAccessor, params: &mut Vec<L2CValue>) {
    let bone = params[1].get_hash().hash;
    let aura = fighter_aura(boma);
    if let Some(growth) = weapon_growth(boma, bone, true) {
        grow_box(params, 2, [3, 6], growth, aura);
    }
}

// the size of an effect that goes by Aura, like Lucario's hands
fn aura_effect_size(aura: f32) -> f32 {
    let t = ((aura - MIN_SCALE_AURA) / (MAX_SCALE_AURA - MIN_SCALE_AURA)).clamp(0.0, 1.0);
    MIN_SCALE + (MAX_SCALE - MIN_SCALE) * t
}

// the aura on their hands, or the next part down BODY_CHAIN, always on while they're alive, sized by their Aura
// like Lucario's
unsafe fn aura_effects(boma: &mut BattleObjectModuleAccessor, aura: f32) {
    let ids = [vars::common::instance::AURA_EFFECT_L, vars::common::instance::AURA_EFFECT_R];
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY]) {
        for id in ids.iter().copied() {
            kill_kept(boma, id);
        }
        return;
    }
    let size = aura_effect_size(aura);
    let (joints, pos) = body_spot(boma, BODY_HANDS);
    for (id, joint) in ids.iter().zip(joints).filter(|(_, joint)| *joint != 0) {
        let mut handle = VarModule::get_int(boma.object(), *id) as u32;
        if handle == 0 || !EffectModule::is_exist_effect(boma, handle) {
            handle = follow_effect(boma, AURA_EFFECT, Hash40::new_raw(joint), &pos, &Vector3f::zero(), size);
            if handle == 0 {
                handle = follow_effect(boma, AURA_EFFECT_FALLBACK, Hash40::new_raw(joint), &pos, &Vector3f::zero(), size);
            }
            VarModule::set_int(boma.object(), *id, handle as i32);
        }
        if handle != 0 {
            EffectModule::set_scale(boma, handle, &Vector3f::new(size, size, size));
        }
    }
}

// a fighter starting a match: their model is looked up again, and they hold nothing
unsafe extern "C" fn aura_fighter_start(fighter: &mut L2CFighterCommon) {
    VarModule::set_int(fighter.battle_object, vars::common::instance::BODY_MODEL, 0);
    for slot in 0..HELD_SLOTS {
        VarModule::set_int(fighter.battle_object, vars::common::instance::HELD_FRAME + slot, 0);
    }
}

// every frame, every fighter (opff.rs): works out their Aura, keeps track of whether they're in a move,
// carries their moves farther, and keeps the aura effects up
pub unsafe extern "C" fn aura_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_aura_on() {
        return;
    }
    item_auras();
    if !is_aura_fighter(boma) {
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
    grow_weapons(boma, aura);
    size_articles(boma);
    for slot in 0..HELD_SLOTS {
        VarModule::countdown_int(boma.object(), vars::common::instance::HELD_FRAME + slot, 0);
    }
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
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, 0.0);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_SIZE_SET, 0.0);
    let id = boma.battle_object_id;
    if is_aura_on() && !ARTICLES.iter().any(|article| article.0 == id) {
        ARTICLES.push((id, false));
    }
}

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

// the art glow: the aura on Shulk's body, his shulk_monadarts_<art>_ef sets added to the common bank as sys_monadarts_<art>_ef,
// or, while the common bank doesn't have them, the common buff glow tinted the art's colour
const GLOW_EFFECT: [&str; ART_COUNT] = ["sys_monadarts_jump_ef", "sys_monadarts_speed_ef", "sys_monadarts_shield_ef", "sys_monadarts_buster_ef", "sys_monadarts_smash_ef"];
// Buster's for fighters with no sword in hand: Smash's round aura in Buster's colours, since Buster's own is a line made for a blade
const BUSTER_BODY_EFFECT: &str = "sys_monadarts_buster_body_ef";
const GLOW_EFFECT_FALLBACK: &str = "sys_status_all_up";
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

// plays a sound effect on the fighter
unsafe fn play_sound(boma: &mut BattleObjectModuleAccessor, sound: &str) {
    SoundModule::play_se(boma, Hash40::new(sound), true, false, false, false, enSEType(0));
}

// fighters who have the mode: everyone but Shulk, while it's on
unsafe fn is_monado_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_monado_on() && boma.is_fighter() && boma.kind() != *FIGHTER_KIND_SHULK
}

// the input that starts a pick for this fighter, None when they don't have the mode (mode_inputs.rs)
pub unsafe fn monado_input(boma: &mut BattleObjectModuleAccessor) -> Option<mode_input::ModeInput> {
    if is_monado_fighter(boma) { config::modes().monado_arts } else { None }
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
    if !is_monado_fighter(boma) {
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
    is_monado_fighter(boma) && matches!(active_art(boma), Some(JUMP | SPEED | SHIELD))
}

// the common shield params under Shield: shield_max (its size) and shield_recovery1 (its regen)
pub unsafe fn monado_common_param(boma: &mut BattleObjectModuleAccessor, param_hash: u64, value: f32) -> f32 {
    if !is_monado_fighter(boma) || active_art(boma) != Some(SHIELD) {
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
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as u32;
    let _ = dionysus_api::hud_entry(entry, &action);
}

// the icon shows art `art`, the last one picked as the old icon sliding out, coloured if it can be
// picked and grey if it's on cooldown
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
    let state = if cooldown(boma, art) > 0 { "empty" } else { "select" };
    monado_hud(boma, Play(&format!("mode_{}_{:02}", state, art)));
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

// the game's own effect size for each fighter (fighter_param's effect_scale), next to Shulk's, since the glows
// are made for his body
const SHULK_EFFECT_SCALE: f32 = 1.05;
unsafe fn glow_size(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let scale = WorkModule::get_param_float(boma, hash40("effect_scale"), 0);
    if scale > 0.0 { scale / SHULK_EFFECT_SCALE } else { 1.0 }
}

// what Aura multiplies the arts' body effects by, the same as the aura on the hands. 1.0 without aura mode, or for Lucario
unsafe fn glow_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if is_aura_on() && is_aura_fighter(boma) { aura_effect_size(fighter_aura(boma)) } else { 1.0 }
}

// the part each art's glow goes on, as on Shulk (main 0x116cf10 on): feet, torso, sword, hands
const GLOW_PART: [i32; ART_COUNT] = [BODY_FEET, BODY_FEET, BODY_WAIST, BODY_SWORD, BODY_HANDS];

const GLOW_HANDLES: [i32; 2] = [vars::common::instance::MONADO_EFFECT, vars::common::instance::MONADO_EFFECT_2];

// kills the art glow and clears its handles
unsafe fn kill_glow(boma: &mut BattleObjectModuleAccessor) {
    for id in GLOW_HANDLES {
        kill_kept(boma, id);
    }
}

// one of the glow's effects stays up for the whole art; one cut off (status change, hitlag) is asked for again
unsafe fn keep_glow_on(boma: &mut BattleObjectModuleAccessor, art: usize, effect: &str, id: i32, joint: Hash40, pos: &Vector3f, rot: &Vector3f, size: f32) {
    let handle = VarModule::get_int(boma.object(), id) as u32;
    if handle != 0 && EffectModule::is_exist_effect(boma, handle) {
        // Aura changes while the art is on
        if is_aura_on() {
            EffectModule::set_scale(boma, handle, &Vector3f::new(size, size, size));
        }
        return;
    }
    let mut handle = follow_effect(boma, effect, joint, pos, rot, size);
    if handle == 0 {
        handle = follow_effect(boma, GLOW_EFFECT_FALLBACK, joint, pos, rot, size);
        if handle != 0 {
            let (r, g, b) = ART_COLOR[art];
            EffectModule::set_rgb(boma, handle, r, g, b);
        }
    }
    VarModule::set_int(boma.object(), id, handle as i32);
}

// claude code: where Buster's fire goes on a sword. it's made for the Monado: its emitters sit 5 to 8 units up +X from the bone,
// in a line along it. so it starts at the grip, turned (degrees) the way the blade points and sized to it.
// None without a blade
unsafe fn buster_blade(boma: &mut BattleObjectModuleAccessor) -> Option<([u64; 2], Vector3f, f32)> {
    const FIRE_MIDDLE: f32 = 7.0;
    let (joints, middle) = body_spot(boma, BODY_SWORD);
    let reach = middle.x.abs().max(middle.y.abs()).max(middle.z.abs());
    if reach == 0.0 {
        return None;
    }
    let (turn_y, turn_z) = if middle.y != 0.0 {
        (0.0, 90.0 * middle.y.signum())
    } else if middle.z != 0.0 {
        (-90.0 * middle.z.signum(), 0.0)
    } else if middle.x < 0.0 {
        (0.0, 180.0)
    } else {
        (0.0, 0.0)
    };
    Some((joints, Vector3f::new(0.0, turn_y, turn_z), reach / FIRE_MIDDLE))
}

// the art's glow on each of its bones
unsafe fn keep_glow(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let blade = if art == BUSTER { buster_blade(boma) } else { None };
    let (effect, joints, pos, rot, size) = match blade {
        Some((joints, rot, size)) => (GLOW_EFFECT[art], joints, Vector3f::zero(), rot, size),
        None => {
            let effect = if art == BUSTER { BUSTER_BODY_EFFECT } else { GLOW_EFFECT[art] };
            let (joints, pos) = body_spot(boma, GLOW_PART[art]);
            (effect, joints, pos, Vector3f::zero(), glow_size(boma))
        }
    };
    let size = size * glow_aura(boma);
    for (id, joint) in GLOW_HANDLES.iter().copied().zip(joints).filter(|(_, joint)| *joint != 0) {
        keep_glow_on(boma, art, effect, id, Hash40::new_raw(joint), &pos, &rot, size);
    }
}

// Shulk's activation flash (effect_specialn<art>): sys_equip_end on both feet, scale 0.4, the art's colour
unsafe fn start_flash(boma: &mut BattleObjectModuleAccessor, art: usize) {
    let (r, g, b) = ART_COLOR[art];
    let size = 0.4 * glow_size(boma) * glow_aura(boma);
    let (joints, pos) = body_spot(boma, BODY_FEET);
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
    set_slots(boma, ART_SLOTS[art]);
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
        let handle = follow_effect(boma, WHEEL_CENTER, Hash40::new("bust"), &Vector3f::zero(), &Vector3f::zero(), 1.0);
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
            wheel_point(boma, pointed as usize);
        } else if age > WHEEL_HOLD_FRAME {
            set_effect_time_scale(sector, WHEEL_HOLD_RATE);
        }
    }
    let age = VarModule::get_int(object, vars::common::instance::MONADO_SECTOR_FRAME);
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
    if cooldown(boma, art) == 0 {
        hud_show_art(boma, art);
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
        if !mode_inputs::is_open(boma, InputMode::MonadoArts) {
            return;
        }
        VarModule::on_flag(object, vars::common::instance::MONADO_MENU);
        VarModule::set_int(object, vars::common::instance::MONADO_MENU_FRAME, 0);
        VarModule::set_int(object, vars::common::instance::MONADO_SELECT, 0);
        return;
    }
    if mode_inputs::is_held(boma, InputMode::MonadoArts) {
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
    set_slots(boma, (1.0, 1.0, 1.0, 1.0));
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
    body_model(boma);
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
// the fighter holding the screen effect: only they can take it off
static mut WITCH_SCREEN_OWNER: Option<u32> = None;

// the fighter a hitbox's object traces back to, itself if it's one
unsafe fn hit_owner(attacker_id: u32) -> Option<u32> {
    if !sv_battle_object::is_active(attacker_id) {
        return None;
    }
    let owner = if sv_battle_object::category(attacker_id) == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        attacker_id
    } else {
        TeamModule::team_owner_id(sv_battle_object::module_accessor(attacker_id)) as u32
    };
    active_fighter(owner).map(|_| owner)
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
    if is_witch_on() {
        witch_hit(attacker_id, foe_id, damage);
    }
    let result = original!()(manager, attacker_id, foe_id, damage, kind, meteor);
    if is_crit_on() {
        if let Some(foe) = active_fighter(foe_id) {
            if VarModule::has_var_module(foe.object()) {
                crit_show(foe);
            }
        }
    }
    result
}

// Witch Time's checks and formula: the foe keeps the longest base slow and whose it is until they can be slowed
// (witch_apply)
unsafe fn witch_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    let (Some(foe), Some(owner_id)) = (active_fighter(foe_id), hit_owner(attacker_id)) else { return };
    if damage <= 0.0 || owner_id == foe_id {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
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

// the foe's effects and loop sound off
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
        play_sound(boma, WITCH_END_SOUND);
    }
}

// true while a cut-in (a crit's zoom, or any other) is up, or its backdrop is still being cleared
unsafe fn is_cut_in_up() -> bool {
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    // FighterCutInManager's singleton
    let instance = *((text + 0x52b9850) as *const *const *const u8);
    if instance.is_null() || (*instance).is_null() {
        return false;
    }
    let manager = *instance;
    *manager.add(0xb9) != 0 || *manager.add(0x1e8) != 0
}

// the screen effect off, by the fighter holding it
unsafe fn witch_screen_clear() {
    if let Some(owner_id) = WITCH_SCREEN_OWNER {
        if sv_battle_object::is_active(owner_id) {
            EffectModule::remove_screen(sv_battle_object::module_accessor(owner_id), Hash40::new(WITCH_SCREEN), WITCH_SCREEN_FADE);
        }
    }
    WITCH_SCREEN_OWNER = None;
}

// claude code: the screen effect is on while anyone's slowed, but waits out cut-ins. the game shows one screen
// effect at a time, and a cut-in ending wipes the tint of whichever is up
unsafe fn witch_screen_tick(boma: &mut BattleObjectModuleAccessor) {
    let is_wanted = (0..8).any(|entry| WITCH_SLOWED[entry]) && !is_cut_in_up();
    if is_wanted && WITCH_SCREEN_OWNER.is_none() {
        EffectModule::req_screen(boma, Hash40::new(WITCH_SCREEN), false, false, false);
        WITCH_SCREEN_OWNER = Some(boma.battle_object_id);
    } else if !is_wanted && WITCH_SCREEN_OWNER.is_some() {
        witch_screen_clear();
    }
}

// the foe's clock, purple glow and loop sound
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
    witch_screen_tick(boma);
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
    witch_screen_clear();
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
    let foe = *damage_module.add(1) as *mut BattleObjectModuleAccessor;
    let log = *(event.add(0x28) as *const *const u8);
    // skipped by the original
    if log.is_null() || *log.add(0x37) != 0 {
        return original!()(damage_module, event);
    }
    let (attacker_id, id, is_abs) = crit_log(log);
    // claude code: every hit (crit mode or not) marks the foe inescapable or not (general_statuses/damage.rs)
    crate::fighters::common::general_statuses::damage::note_inescapable(foe, attacker_id, id, is_abs);
    if !is_crit_on() {
        return original!()(damage_module, event);
    }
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
    // the last match's are gone, and their ids get used again
    ARTICLES.clear();
    ITEM_SIZES.clear();
    crate::hud_gauges::forget_cards();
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
        .on_line(Main, aura_article_frame)
        .install();
    crate::hud_gauges::install();
    skyline::install_hooks!(
        match_setup_hook_divergence,
        set_power_hook,
        set_scale_hook,
        collision_hit_hook,
        crit_damage_hook,
        crit_knockback_hook
    );
}
