// claude code: Divergence's player settings, read from sd:/ultimate/divergence/config.toml. three
// tables, one entry per line, and nothing is on unless the file adds it:
// - [modes] adds roster-wide systems: `crit` (always on), `crit.rand` (a coin flip each match) or
//   `crit.rand_solo` (a coin flip too, but only when no other mode came on, and if several rand_solo
//   modes win theirs, one of them is picked evenly). see resolve_modes
//   a mode a player opens (monado_arts) can also take its input: `monado_arts.236_attack_special`, with rand
//   before or after it. no input = guard + special. see src/mode_input.rs
// - [variants] adds divergent variants, by name (marth_reflet). these only count at boot, since
//   Dionysus has to know its clones by then
// - [customs] gives costume slots Sm4sh custom specials: `mario.c05.1333`, or `mario.c05.rand` for
//   random ones each match (below; a slot not listed has none)
// the file is read at boot, then again as each match loads (reload()), which also rolls everything random
// again. a line that doesn't read right is logged and skipped. if the file goes missing, the last
// settings stay
use crate::{consts::{globals::*, *}, ext::*, mode_input::ModeInput, VarModule};
use smash::app::{lua_bind::*, *};
use smash::lib::{L2CValue, lua_const::*, utility::Variadic};
use smash::lua2cpp::L2CFighterCommon;
use std::collections::{BTreeMap, HashMap};
use std::convert::TryInto;
use std::fs::DirEntry;
use std::path::Path;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::OnceLock;

const FOLDER: &str = "sd:/ultimate/divergence";
const PATH: &str = "sd:/ultimate/divergence/config.toml";

// what a missing file is made with
const EMPTY_FILE: &str = "[modes]\n\n[variants]\n\n[customs]\n";

// the modes in play this match, worked out from [modes] by resolve_modes
#[derive(Clone, Default, Debug)]
pub struct Modes {
    pub aura: bool,
    // config name monado_arts: Shulk's Monado Arts for everyone but Shulk (fighters/common/src/modes.rs), with
    // the input that opens them
    pub monado_arts: Option<ModeInput>,
    // every fighter's hits slow the foe like Bayonetta's Witch Time (fighters/common/src/modes.rs)
    pub witch_time: bool,
    // every fighter's hits can crit like Hero's smash attacks (fighters/common/src/modes.rs)
    pub crit: bool,
}

impl Modes {
    // turns a mode on by its config name. false for a name that isn't a mode, or an input on a mode without one
    fn add(&mut self, name: &str, input: Option<ModeInput>) -> bool {
        match name {
            "monado_arts" => self.monado_arts = Some(input.unwrap_or(ModeInput::DEFAULT)),
            _ if input.is_some() => return false,
            "aura" => self.aura = true,
            "witch_time" => self.witch_time = true,
            "crit" => self.crit = true,
            _ => return false
        }
        true
    }
}

// when a listed mode comes on
#[derive(Clone, Copy)]
enum ModeRule {
    Fixed,
    Rand,
    RandSolo
}

// a listed slot's customs
#[derive(Clone, Copy)]
enum CustomRule {
    // neutral, side, up, down, each 1 to 3
    Numbers([u8; 4]),
    Rand
}

#[derive(Clone, Default)]
pub struct Config {
    // the file's lines. a mode or slot listed twice goes by its last line
    mode_rules: BTreeMap<String, (ModeRule, Option<ModeInput>)>,
    variants: Vec<String>,
    customs: BTreeMap<(String, usize), CustomRule>,
    // this match's rolls
    pub modes: Modes,
    pub custom_slots: Vec<CustomSlot>,
}

// one slot of [customs]
#[derive(Clone)]
pub struct CustomSlot {
    pub fighter: String,
    pub slot: usize,
    // neutral, side, up, down, each 1 to 3
    pub numbers: [u8; 4]
}

// costume slots run from c00 to c255
const SLOT_COUNT: usize = 256;

// "c01" -> 1
fn parse_slot(name: &str) -> Option<usize> {
    name.strip_prefix('c')?.parse().ok().filter(|slot| *slot < SLOT_COUNT)
}

// "1121" -> [1, 1, 2, 1]
fn parse_numbers(text: &str) -> Option<[u8; 4]> {
    let numbers: Vec<u8> = text.bytes().map(|digit| digit.wrapping_sub(b'0')).collect();
    let valid = numbers.iter().all(|number| (1..=3).contains(number));
    if valid { numbers.try_into().ok() } else { None }
}

// a random number below `count`, from the console's random number generator
fn random_below(count: usize) -> usize {
    let mut bytes = [0u8; 8];
    unsafe { skyline::nn::os::GenerateRandomBytes(bytes.as_mut_ptr(), bytes.len() as u64); }
    (u64::from_le_bytes(bytes) % count as u64) as usize
}

// true half the time
fn coin_flip() -> bool {
    random_below(2) == 0
}

impl Config {
    // reads one line of a table. false if it doesn't read right
    fn add_line(&mut self, table: &str, line: &str) -> bool {
        let parts: Vec<&str> = line.split('.').map(str::trim).collect();
        match (table, parts.as_slice()) {
            ("modes", [name, settings @ ..]) => {
                let (mut rule, mut input) = (None, None);
                for setting in settings {
                    match *setting {
                        "rand" if rule.is_none() => rule = Some(ModeRule::Rand),
                        "rand_solo" if rule.is_none() => rule = Some(ModeRule::RandSolo),
                        text if input.is_none() => {
                            input = ModeInput::parse(text);
                            if input.is_none() {
                                return false;
                            }
                        }
                        _ => return false
                    }
                }
                if !Modes::default().add(name, input) {
                    return false;
                }
                self.mode_rules.insert(name.to_string(), (rule.unwrap_or(ModeRule::Fixed), input));
            }
            ("variants", [name]) => self.variants.push(name.to_string()),
            ("customs", [fighter, slot, numbers]) => {
                let rule = match *numbers {
                    "rand" => Some(CustomRule::Rand),
                    numbers => parse_numbers(numbers).map(CustomRule::Numbers)
                };
                match (parse_slot(slot), rule) {
                    (Some(slot), Some(rule)) => { self.customs.insert((fighter.to_string(), slot), rule); }
                    _ => return false
                }
            }
            _ => return false
        }
        true
    }

    // fixed modes come on, rand modes on a coin flip each. then, only if none of those came on, every
    // rand_solo mode flips its own coin, and one of the winners is picked evenly
    fn resolve_modes(&mut self) {
        self.modes = Modes::default();
        let mut any = false;
        let mut solo = vec![];
        for (name, (rule, input)) in &self.mode_rules {
            match rule {
                ModeRule::RandSolo => {
                    if coin_flip() {
                        solo.push((name.as_str(), *input));
                    }
                }
                ModeRule::Rand if !coin_flip() => {}
                _ => any |= self.modes.add(name, *input)
            }
        }
        if !any && !solo.is_empty() {
            let (name, input) = solo[random_below(solo.len())];
            self.modes.add(name, input);
        }
    }

    // every listed slot's numbers, a rand slot's rolled
    fn resolve_customs(&mut self) {
        self.custom_slots = self.customs.iter()
            .map(|((fighter, slot), rule)| CustomSlot {
                fighter: fighter.clone(),
                slot: *slot,
                numbers: match rule {
                    CustomRule::Numbers(numbers) => *numbers,
                    CustomRule::Rand => std::array::from_fn(|_| random_below(3) as u8 + 1)
                }
            })
            .collect();
    }

    // reads config.toml. None if it can't be read
    fn read() -> Option<Config> {
        let text = match std::fs::read_to_string(PATH) {
            Ok(text) => text,
            Err(error) => {
                crate::log(&format!("[Divergence] {} couldn't be read: {}", PATH, error));
                return None;
            }
        };
        let mut config = Config::default();
        let mut table = "";
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.starts_with('[') {
                table = line.trim_matches(|c| c == '[' || c == ']').trim();
            } else if !line.is_empty() && !config.add_line(table, line) {
                crate::log(&format!("[Divergence] config: [{}] {} skipped, it doesn't read right", table, line));
            }
        }
        Some(config)
    }

    // true when the file gives this mode a rule, whether or not it's on this match
    pub fn mode_listed(&self, name: &str) -> bool {
        self.mode_rules.contains_key(name)
    }

    // a variant is on when the file lists it
    pub fn variant_enabled(&self, name: &str) -> bool {
        self.variants.iter().any(|variant| variant == name)
    }
}

// the settings in use now, null before the first read
static CONFIG: AtomicPtr<Config> = AtomicPtr::new(std::ptr::null_mut());

// the settings in use now, read the first time anything asks
pub fn config() -> &'static Config {
    if CONFIG.load(Ordering::Acquire).is_null() {
        if !Path::new(PATH).exists() {
            let _ = std::fs::create_dir_all(FOLDER);
            let _ = std::fs::write(PATH, EMPTY_FILE);
        }
        use_config(Config::read().unwrap_or_default());
    }
    unsafe { &*CONFIG.load(Ordering::Acquire) }
}

// reads the file again and rolls again, as a match loads (modes.rs). if the file can't be read, the
// settings from before are kept, with a fresh roll
pub fn reload() {
    let last = config();
    use_config(Config::read().unwrap_or_else(|| last.clone()));
}

// rolls what's random and puts these settings in use. the last ones are left in memory (a few hundred bytes a
// match), so anything still reading them is safe
fn use_config(mut config: Config) {
    config.resolve_modes();
    config.resolve_customs();
    crate::log(&format!("[Divergence] config: {:?}", config.modes));
    CONFIG.store(Box::into_raw(Box::new(config)), Ordering::Release);
}

// the [modes] table, for the checks that run every frame
pub fn modes() -> &'static Modes {
    &config().modes
}

// claude code: custom moveset support. a single-slot moveset (SSM) marks its slots with a .marker file in
// fighter/<name>/model/body/cXX/ of its mod folder, the same signal Ultimate S and SSBEXO read. Divergence's
// fighter edits run on every slot except marked ones, so a marked slot plays its own moveset on top of
// vanilla, and skins on added slots still get Divergence. universal mechanics (common) stay on every slot.
//
// two halves:
// - smashline scripts: make each fighter or article agent with `config::agent` instead of
//   `Agent::new`, and smashline itself skips the marked slots (acmd, status, opff and on_start alike)
// - everything smashline doesn't route (skyline hooks, common code that checks for one fighter):
//   `config::is_custom` before running the edit

// slots marked per fighter folder name ("lucario", "littlemac"...), filled once by scan_movesets()
static MARKED: OnceLock<HashMap<String, Vec<usize>>> = OnceLock::new();

// what's in a folder, nothing if it isn't there
pub fn entries(folder: impl AsRef<Path>) -> impl Iterator<Item = DirEntry> {
    std::fs::read_dir(folder).into_iter().flatten().flatten()
}

// finds every marked slot in an enabled mod folder (ARCropolis skips folders starting with a dot)
pub fn scan_movesets() {
    let mut marked: HashMap<String, Vec<usize>> = HashMap::new();
    for folder in entries("sd:/ultimate/mods") {
        if folder.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        for fighter in entries(folder.path().join("fighter")) {
            let mut moveset: Vec<usize> = entries(fighter.path().join("model/body"))
                .filter(|body| entries(body.path()).any(|file| file.path().extension().map_or(false, |ext| ext == "marker")))
                .filter_map(|body| parse_slot(&body.file_name().to_string_lossy()))
                .collect();
            if moveset.is_empty() {
                continue;
            }
            moveset.sort();
            let name = fighter.file_name().to_string_lossy().into_owned();
            crate::log(&format!("[Divergence] custom moveset for {} in {}: slots {:?}", name, folder.file_name().to_string_lossy(), moveset));
            crate::hud_gauges::scan(&folder.path());
            marked.entry(name).or_default().extend(moveset);
        }
    }
    let _ = MARKED.set(marked);
}

// the costume slots an SSM marker file claims for this fighter
fn marked(fighter: &str) -> &'static [usize] {
    MARKED.get()
        .and_then(|marked| marked.get(fighter))
        .map_or(&[], |slots| slots.as_slice())
}

// true when this fighter's slot is a marked SSM slot
pub fn is_marked(fighter: &str, slot: usize) -> bool {
    marked(fighter).contains(&slot)
}

// a smashline agent for a fighter ("lucario") or one of its articles ("lucario_auraball"), limited to
// the fighter's unmarked slots. with nothing marked it stays a plain agent for every slot
pub fn agent(name: &str) -> smashline::Agent {
    let mut agent = smashline::Agent::new(name);
    // Nana follows Popo's slots, so the Ice Climbers' marks sit in Popo's folder
    let fighter = match name.split('_').next().unwrap_or(name) {
        "nana" => "popo",
        fighter => fighter
    };
    let marked = marked(fighter);
    if !marked.is_empty() {
        agent.set_costume((0..SLOT_COUNT).filter(|slot| !marked.contains(slot)).collect());
    }
    agent
}

// the fighter itself, or the fighter that owns a weapon. None for anything else
pub unsafe fn fighter_of(boma: *mut BattleObjectModuleAccessor) -> Option<*mut BattleObjectModuleAccessor> {
    let category = utility::get_category(&mut *boma);
    if category == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return Some(boma);
    }
    if category != *BATTLE_OBJECT_CATEGORY_WEAPON {
        return None;
    }
    let owner_id = (*boma).get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32;
    if !sv_battle_object::is_active(owner_id) {
        return None;
    }
    Some(sv_battle_object::module_accessor(owner_id))
}

// claude code: Dionysus clones count as custom movesets too. a clone runs its own scripts, but
// utility::get_kind answers its base's kind, so by kind alone a Lucario clone looks like Lucario and
// would get Divergence's Lucario edits. Dionysus exports clone_engine_fighter_kind_v1, which answers a
// fighter's clone kind (-1 for a vanilla fighter). it's looked up once, the first time a match asks;
// without Dionysus the symbol isn't there and no fighter is a clone
type CloneKind = extern "C" fn(*mut BattleObjectModuleAccessor) -> i32;

// true when the fighter is a Dionysus clone
unsafe fn is_clone(fighter: *mut BattleObjectModuleAccessor) -> bool {
    static mut CLONE_KIND: Option<Option<CloneKind>> = None;
    if CLONE_KIND.is_none() {
        let mut address: usize = 0;
        skyline::nn::ro::LookupSymbol(&mut address, "clone_engine_fighter_kind_v1\0".as_ptr() as _);
        CLONE_KIND = Some(if address == 0 { None } else { Some(std::mem::transmute(address)) });
    }
    match CLONE_KIND {
        Some(Some(clone_kind)) => clone_kind(fighter) >= 0,
        _ => false
    }
}

// true when this fighter, or the fighter that owns this weapon, is on a slot `fighter`'s custom
// moveset marked, or is a Dionysus clone, so Divergence's edits for that fighter should leave it alone
pub unsafe fn is_custom(boma: *mut BattleObjectModuleAccessor, fighter: &str) -> bool {
    let owner = match fighter_of(boma) {
        Some(owner) => owner,
        None => return false
    };
    if is_clone(owner) {
        return true;
    }
    let marked = marked(fighter);
    if marked.is_empty() {
        return false;
    }
    let slot = (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    slot >= 0 && marked.contains(&(slot as usize))
}

// the same for code that runs on every fighter: the folder is looked up by the fighter's own name
pub unsafe fn is_custom_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    let agent = boma.object().agent_kind_hash.hash;
    let folder = MARKED.get()
        .and_then(|marked| marked.keys().find(|name| smash::hash40(&format!("fighter_kind_{}", name)) == agent))
        .map_or("", |name| name.as_str());
    is_custom(boma, folder)
}

// claude code: a fighter's params, slotted. ARCropolis patches a param file for every slot, so Divergence's
// per-fighter param patches live with each fighter instead (fighters/<name>/param/: vl.prcxml for its
// vl.prc, fighter_param.prcxml for its row of fighter_param_table), are built into the plugin and are
// handed out by the get_param hooks (function_hooks/get_param.rs) on unmarked slots only. Ultimate S and
// SSBEXO slot params through the same hooks (via lib_paramconfig); here the prcxml stays the source
#[derive(Clone, Copy)]
pub enum Param {
    Int(i32),
    Float(f32),
    // the game's own value: lets a ParamOverride skip a custom's row
    Vanilla
}

// (param, field) -> value. a fighter attribute (fighter_param.prcxml) is keyed (attribute, 0), the way
// the game asks for it
type ParamMap = HashMap<(u64, u64), Param>;

// one per fighter that registered its params. every: for all its unmarked slots. customs: the rows of
// its Sm4sh customs (below) that the game doesn't read by itself, over that
struct FighterParams {
    kind: i32,
    fighter: &'static str,
    every: ParamMap,
    customs: Vec<(Special, u8, ParamMap)>
}

static mut PARAMS: Vec<FighterParams> = Vec::new();

// a prcxml hash: a name, or a raw hash written as 0x...
fn prc_hash(text: &str) -> Option<u64> {
    match text.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => Some(smash::hash40(text))
    }
}

// the text between `<tag ... attribute="` and the next quote
fn prc_attribute<'a>(line: &'a str, attribute: &str) -> Option<&'a str> {
    let start = line.find(&format!("{}=\"", attribute))? + attribute.len() + 2;
    line[start..].split('"').next()
}

// reads a prcxml into params: every int and float at the top level (keyed with field 0), in a
// top-level struct, or in one row of a top-level list ("0", the entry the game reads, or a Sm4sh
// custom's; the other indexes don't count). anything nested deeper is skipped
fn parse_prcxml(text: &str, row: &str, params: &mut ParamMap) {
    let mut group: Option<u64> = None;
    let mut in_list = false;
    let mut in_entry = false;
    let mut active = false;
    let mut skip_depth = 0;
    for line in text.lines().map(str::trim) {
        let opens_group = line.starts_with("<list hash=") || line.starts_with("<struct hash=");
        if skip_depth > 0 {
            if opens_group {
                skip_depth += 1;
            } else if line.starts_with("</struct") || line.starts_with("</list") {
                skip_depth -= 1;
            }
            continue;
        }
        if opens_group && group.is_some() {
            skip_depth = 1;
        } else if opens_group {
            group = prc_attribute(line, "hash").and_then(prc_hash);
            in_list = line.starts_with("<list");
            active = !in_list;
        } else if line.starts_with("<struct index=") {
            in_entry = true;
            active = prc_attribute(line, "index") == Some(row);
        } else if line.starts_with("</struct") && in_entry {
            in_entry = false;
            active = false;
        } else if line.starts_with("</struct") || line.starts_with("</list") {
            group = None;
            active = false;
        } else if line.starts_with("<float ") || line.starts_with("<int ") {
            let field = match prc_attribute(line, "hash").and_then(prc_hash) {
                Some(field) => field,
                None => continue
            };
            let key = match group {
                None => (field, 0),
                Some(group) if active => (group, field),
                Some(_) => continue
            };
            let value = match line.split('>').nth(1).and_then(|rest| rest.split('<').next()) {
                Some(value) => value.trim(),
                None => continue
            };
            let param = if line.starts_with("<float ") {
                value.parse::<f32>().ok().map(Param::Float)
            } else {
                value.parse::<i32>().ok().map(Param::Int)
            };
            if let Some(param) = param {
                params.insert(key, param);
            }
        }
    }
}

// registers the rows of a fighter's Sm4sh customs: row 1 for number 2, row 2 for 3
pub fn custom_params(kind: i32, fighter: &'static str, lists: &[(&str, Special)], vl: &str) {
    let mut customs = vec![];
    for number in 2..=3u8 {
        let mut row = HashMap::new();
        parse_prcxml(vl, &(number - 1).to_string(), &mut row);
        for (list, special) in lists {
            let list = smash::hash40(list);
            let params: ParamMap = row.iter()
                .filter(|((group, _), _)| *group == list)
                .map(|(key, value)| (*key, *value))
                .collect();
            customs.push((*special, number, params));
        }
    }
    params_entry(kind, fighter).customs = customs;
}

// a fighter's entry in PARAMS, made on the first call
fn params_entry(kind: i32, fighter: &'static str) -> &'static mut FighterParams {
    unsafe {
        if !has_params(kind) {
            PARAMS.push(FighterParams { kind, fighter, every: HashMap::new(), customs: vec![] });
        }
        PARAMS.iter_mut().find(|params| params.kind == kind).unwrap()
    }
}

// true when this fighter kind registered params
pub fn has_params(kind: i32) -> bool {
    unsafe { PARAMS.iter().any(|params| params.kind == kind) }
}

// Divergence's value for this param, if the fighter (or the weapon's owner) has one and isn't on a custom
// moveset's slot
pub unsafe fn slot_param(boma: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if PARAMS.is_empty() && OVERRIDES.is_empty() {
        return None;
    }
    let owner = fighter_of(boma)?;
    if let Some(value) = param_override(boma, owner, param_type, param_hash) {
        return Some(value);
    }
    if PARAMS.is_empty() {
        return None;
    }
    let kind = utility::get_kind(&mut *owner);
    let params = PARAMS.iter().find(|params| params.kind == kind)?;
    let key = (param_type, param_hash);
    let value = *params.customs.iter()
        .filter_map(|(special, number, custom)| custom.get(&key).map(|value| (special, number, value)))
        .find(|(special, number, _)| custom_number(owner, **special) == **number)
        .map(|(_, _, value)| value)
        .or_else(|| params.every.get(&key))?;
    if is_custom(owner, params.fighter) {
        return None;
    }
    Some(value)
}

// claude code: a fighter's own say over a param, asked before its slotted rows: for values one object
// needs and another of the same list doesn't (Palutena's reflection board is Counter's and Reflect
// Barrier's, one list row for both). boma is what asked (the fighter or one of its weapons), owner the
// fighter. None leaves the param to the usual rules
pub type ParamOverride = unsafe fn(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param>;

static mut OVERRIDES: Vec<(i32, ParamOverride)> = Vec::new();

// registers a fighter kind's param override, replacing any earlier one for that kind
pub fn register_param_override(kind: i32, function: ParamOverride) {
    unsafe {
        OVERRIDES.retain(|(other, _)| *other != kind);
        OVERRIDES.push((kind, function));
    }
}

// a ParamOverride for Fox and Falco: a throw's laser is the same article as Blaster's and takes its speed from
// Blaster's own params, so it would take the custom Blaster's length and speed. it keeps the game's
pub unsafe fn vanilla_throw_lasers(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    let throwing = StatusModule::status_kind(owner) == *FIGHTER_STATUS_KIND_THROW;
    // the game reads the custom's row of param_special_n by itself, so the first row's numbers are spelled out
    if param_type == smash::hash40("param_special_n") {
        if !throwing {
            return None;
        }
        let is_fox = utility::get_kind(&mut *owner) == *FIGHTER_KIND_FOX;
        if param_hash == smash::hash40("blaster_shoot_speed") {
            return Some(Param::Float(if is_fox { 7.0 } else { 4.6 }));
        }
        if param_hash == smash::hash40("blaster_shoot_x") || param_hash == smash::hash40("blaster_air_shoot_x") {
            return Some(Param::Float(6.0));
        }
        if param_hash == smash::hash40("blaster_shoot_y") || param_hash == smash::hash40("blaster_air_shoot_y") {
            return Some(Param::Float(if is_fox { 1.2 } else { 1.0 }));
        }
        return None;
    }
    if param_type != smash::hash40("param_blaster_bullet") || utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_WEAPON {
        return None;
    }
    let motion = MotionModule::motion_kind(boma);
    let is_throw = if motion == smash::hash40("fly") {
        false
    } else if ["fly_throw_b", "fly_throw_hi", "fly_throw_lw"].iter().any(|name| motion == smash::hash40(name)) {
        true
    } else {
        // still being made, no animation yet
        throwing
    };
    if is_throw { Some(Param::Vanilla) } else { None }
}

// the registered override's value for this param, if any
unsafe fn param_override(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if OVERRIDES.is_empty() {
        return None;
    }
    let kind = utility::get_kind(&mut *owner);
    let (_, function) = OVERRIDES.iter().find(|(other, _)| *other == kind)?;
    function(boma, owner, param_type, param_hash)
}

// claude code: Sm4sh custom specials, chosen per costume slot in config.toml ([customs],
// above). a slot's four numbers are neutral, side, up and down: 1 is the Divergence special, 2
// and 3 the fighter's two Sm4sh customs. a number nobody has ported yet stays 1, so a slot is free to
// ask for anything. an SSM's marked slot and a Dionysus clone (above) ignore their customs: the
// moveset owns them
//
// the switch is the game's own custom move system, the way LilyLambda found it
// (github.com/LilyLavender/ssbu-custom-moves-research): waza_customize(special, which one) writes each
// special's number into the fighter (FIGHTER_INSTANCE_WORK_ID_INT_CUSTOMIZE_SPECIAL_*_NO), then runs the
// fighter's WAZA_CUSTOMIZE_CONTROL function, which swaps status scripts. the game calls it on every
// fighter as it's made, with 1s (Miis aside); Divergence calls it again on the first frame of a match.
// so the numbers belong to the fighter, not the slot, and set_custom() can change them any time
//
// three things look at the numbers:
// - ACMD: custom_acmd! installs one script that runs the custom's version, or the usual one
// - params: the lists in vl.prc have a row per number, index number - 1 (romfs/fighter/<x>/param/vl.prcxml
//   fills rows 1 and 2, whole, since vanilla leaves them zeros). the game reads that row by itself, but
//   only in param_special_n, _s, _hi and _lw. any other list (an article's, a reflector's) always gives
//   row 0, so slot_param hands out those rows, read from the same romfs file when the plugin
//   is built (custom_params above)
// - statuses: Custom::statuses, called from the control function, swaps them with custom_status
//
// to port one, the fighter's lib.rs lists its customs:
//     config::register_customs(*FIGHTER_KIND_EXAMPLE, "example", CUSTOMS);
//     config::custom_params(*FIGHTER_KIND_EXAMPLE, "example", &[("param_example", Special::Neutral)], include_str!("../../../romfs/fighter/example/param/vl.prcxml"));
// (no custom_params call when its customs only change param_special_n, _s, _hi and _lw)
// and its scripts (the fighter's or an article's) go on its usual agents with custom_acmd!

#[derive(Clone, Copy, PartialEq)]
pub enum Special {
    Neutral = 0,
    Side = 1,
    Up = 2,
    Down = 3
}

impl Special {
    const ALL: [Special; 4] = [Special::Neutral, Special::Side, Special::Up, Special::Down];
    const NAMES: [&'static str; 4] = ["neutral", "side", "up", "down"];
}

// one ported custom. number: 2 or 3, as in the config (1 only for a fighter whose custom 1 isn't its
// Divergence special; it then applies on slots with a customs config alone). statuses: swaps the statuses it changes, one
// custom_status call each
pub struct Custom {
    pub name: &'static str,
    pub special: Special,
    pub number: u8,
    pub statuses: Option<unsafe fn(&mut L2CFighterCommon)>
}

// a fighter with ported customs
struct Registered {
    kind: i32,
    fighter: &'static str,
    customs: &'static [Custom]
}

static mut REGISTERED: Vec<Registered> = Vec::new();

impl Registered {
    // the custom ported for this special and number, if any
    fn custom(&self, special: Special, number: u8) -> Option<&'static Custom> {
        self.customs.iter().find(|custom| custom.special == special && custom.number == number)
    }
}

// a fighter's ported customs, from its lib.rs install
pub fn register_customs(kind: i32, fighter: &'static str, customs: &'static [Custom]) {
    unsafe {
        REGISTERED.retain(|other| other.kind != kind);
        REGISTERED.push(Registered { kind, fighter, customs });
    }
}

// the customs registration for this fighter's kind, if any
unsafe fn registered(fighter: *mut BattleObjectModuleAccessor) -> Option<&'static Registered> {
    let kind = utility::get_kind(&mut *fighter);
    REGISTERED.iter().find(|registered| registered.kind == kind)
}

// claude code: true when this fighter, or the fighter that owns this weapon, has its costume slot in
// [customs] and its customs are on (a ported fighter, not a custom moveset's slot). custom_number
// answers 1 both for "no config" and "custom 1 picked"; a fighter whose custom 1 differs from its
// Divergence special (Palutena: Sm4sh's side B, Reflect Barrier, in place of Explosive Flame) asks this
pub unsafe fn has_customs(boma: *mut BattleObjectModuleAccessor) -> bool {
    let owner = match fighter_of(boma) {
        Some(owner) => owner,
        None => return false
    };
    let registered = match registered(owner) {
        Some(registered) => registered,
        None => return false
    };
    if is_custom(owner, registered.fighter) {
        return false;
    }
    let slot = (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    config().custom_slots.iter().any(|request| request.fighter == registered.fighter && request.slot as i32 == slot)
}

// which custom this fighter, or the fighter that owns this weapon, plays for a special (1 = the usual).
// 1 for any fighter without ported customs
pub unsafe fn custom_number(boma: *mut BattleObjectModuleAccessor, special: Special) -> u8 {
    let owner = match fighter_of(boma) {
        Some(owner) if registered(owner).is_some() => owner,
        _ => return 1
    };
    let number = (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_CUSTOMIZE_SPECIAL_N_NO + special as i32);
    number.max(0) as u8 + 1
}

// the game's waza_customize, at the same place in 13.0.4 and 13.0.5
#[skyline::from_offset(0x6dd2a0)]
fn waza_customize(lua_module: u64, status: i32, customize_to: i32);

// switches a special to one of its customs, or back to 1
pub unsafe fn set_custom(fighter: &mut L2CFighterCommon, special: Special, number: u8) {
    let boma = fighter.module_accessor;
    let lua_module = *(boma as *mut u64).add(0x190 / 8);
    let customize_to = special as i32 * 4 + number as i32 - 1;
    waza_customize(lua_module, *FIGHTER_STATUS_KIND_SPECIAL_N + special as i32, customize_to);
}

// what a status script was before a custom swapped it, to put back when the special changes again
struct Swapped {
    object: u32,
    special: Special,
    status: i32,
    line: i32,
    original: L2CValue,
    installed: u64
}

static mut SWAPPED: Vec<Swapped> = Vec::new();

// swaps one script of a status (line: LUA_SCRIPT_STATUS_FUNC_*), for Custom::statuses
pub unsafe fn custom_status(fighter: &mut L2CFighterCommon, special: Special, status: i32, line: i32, function: *const ()) {
    let object = (*fighter.battle_object).battle_object_id;
    let original = fighter.sv_get_status_func(&status.into(), &line.into());
    SWAPPED.push(Swapped { object, special, status, line, original, installed: function as u64 });
    fighter.sv_set_status_func(status.into(), line.into(), &mut *(function as *mut skyline::libc::c_void));
}

// a status script as the game set it up, before any custom swapped it (the oldest swap's original)
pub unsafe fn unswapped_status(fighter: &mut L2CFighterCommon, status: i32, line: i32) -> L2CValue {
    let object = (*fighter.battle_object).battle_object_id;
    match SWAPPED.iter().find(|swapped| swapped.object == object && swapped.status == status && swapped.line == line) {
        Some(swapped) => swapped.original.clone(),
        None => fighter.sv_get_status_func(&status.into(), &line.into())
    }
}

// a status script that does nothing
unsafe extern "C" fn no_status_script(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// every script line a status can have
unsafe fn status_lines() -> [i32; 17] {
    [
        *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, *LUA_SCRIPT_STATUS_FUNC_STATUS_END,
        *LUA_SCRIPT_STATUS_FUNC_INIT_STATUS, *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS, *LUA_SCRIPT_STATUS_FUNC_EXEC_STOP,
        *LUA_SCRIPT_STATUS_FUNC_EXEC_STATUS_POST, *LUA_SCRIPT_STATUS_FUNC_EXIT_STATUS, *LUA_SCRIPT_STATUS_FUNC_MAP_CORRECTION,
        *LUA_SCRIPT_STATUS_FUNC_FIX_CAMERA, *LUA_SCRIPT_STATUS_FUNC_FIX_POS_SLOW, *LUA_SCRIPT_STATUS_FUNC_CHECK_DAMAGE,
        *LUA_SCRIPT_STATUS_FUNC_CHECK_ATTACK, *LUA_SCRIPT_STATUS_FUNC_ON_CHANGE_LR, *LUA_SCRIPT_STATUS_FUNC_LEAVE_STOP,
        *LUA_SCRIPT_STATUS_FUNC_NOTIFY_EVENT_GIMMICK, *LUA_SCRIPT_STATUS_FUNC_CALC_PARAM,
    ]
}

// claude code: for Custom::statuses. status `to` runs every script of status `from` (as the game set it
// up), so a special can play another status whole, e.g. a side special's from the neutral input. a line
// `from` lacks becomes a script that does nothing, so none of `to`'s own is left running
pub unsafe fn copy_status(fighter: &mut L2CFighterCommon, special: Special, from: i32, to: i32) {
    for line in status_lines() {
        let source = unswapped_status(fighter, from, line);
        if source.val_type == smash::lib::L2CValueType::Pointer {
            custom_status(fighter, special, to, line, source.get_ptr() as *const ());
            continue;
        }
        let current = fighter.sv_get_status_func(&to.into(), &line.into());
        if current.val_type == smash::lib::L2CValueType::Pointer {
            custom_status(fighter, special, to, line, no_status_script as *const ());
        }
    }
}

// WAZA_CUSTOMIZE_CONTROL: waza_customize runs this once it has written the numbers
unsafe extern "C" fn customs_control(fighter: &mut L2CFighterCommon) -> L2CValue {
    let org = fighter.boma().get_int(*FIGHTER_INSTANCE_WORK_ID_INT_WAZA_CUSTOMIZE_ORG);
    let to = fighter.boma().get_int(*FIGHTER_INSTANCE_WORK_ID_INT_WAZA_CUSTOMIZE_TO);
    let special = match Special::ALL.iter().find(|special| *FIGHTER_STATUS_KIND_SPECIAL_N + **special as i32 == org) {
        Some(special) => *special,
        None => return 0.into()
    };
    let object = (*fighter.battle_object).battle_object_id;
    // the newest swap first, so a script swapped twice ends on its first original
    while let Some(index) = SWAPPED.iter().rposition(|swapped| swapped.object == object && swapped.special == special) {
        let swapped = SWAPPED.remove(index);
        if swapped.original.val_type == smash::lib::L2CValueType::Pointer {
            fighter.sv_set_status_func(swapped.status.into(), swapped.line.into(), &mut *(swapped.original.get_ptr() as *mut skyline::libc::c_void));
        } else {
            fighter.sv_delete_status_func(&swapped.status.into(), &swapped.line.into());
        }
    }
    let number = (to - special as i32 * 4 + 1) as u8;
    let custom = registered(fighter.module_accessor).and_then(|registered| registered.custom(special, number));
    if let Some(custom) = custom {
        crate::log(&format!("[Divergence] customs: object {:#x} {} -> {} ({})", object, Special::NAMES[special as usize], number, custom.name));
    }
    if let Some(statuses) = custom.and_then(|custom| custom.statuses) {
        statuses(fighter);
    }
    0.into()
}

// claude code: a match starts, or training resets (on_start runs for both). the numbers wait for the first
// frame (frame), when the fighter's scripts are running. on a reset the status table still holds this
// fighter's swaps: they go back (newest first), else copy_status would copy a custom's script as the
// "game's" one. on a new match the lua2cpp nro loads anew and rebuilds the table: a record whose script
// is no longer in its line is stale and only dropped (putting stale pointers back crashes)
unsafe extern "C" fn customs_start(fighter: &mut L2CFighterCommon) {
    let registered = match registered(fighter.module_accessor) {
        Some(registered) => registered,
        None => return
    };
    let object = (*fighter.battle_object).battle_object_id;
    let (mut restored, mut dropped) = (0, 0);
    while let Some(index) = SWAPPED.iter().rposition(|swapped| swapped.object == object) {
        let swapped = SWAPPED.remove(index);
        let current = fighter.sv_get_status_func(&swapped.status.into(), &swapped.line.into());
        let live = current.val_type == smash::lib::L2CValueType::Pointer && current.get_ptr() as u64 == swapped.installed;
        if !live {
            dropped += 1;
            continue;
        }
        restored += 1;
        if swapped.original.val_type == smash::lib::L2CValueType::Pointer {
            fighter.sv_set_status_func(swapped.status.into(), swapped.line.into(), &mut *(swapped.original.get_ptr() as *mut skyline::libc::c_void));
        } else {
            fighter.sv_delete_status_func(&swapped.status.into(), &swapped.line.into());
        }
    }
    if restored + dropped > 0 {
        crate::log(&format!("[Divergence] customs: {} start, {} swapped scripts put back, {} stale dropped", registered.fighter, restored, dropped));
    }
    VarModule::on_flag(fighter.battle_object, vars::common::instance::CUSTOMS_PENDING);
}

// first frame after a start or reset: applies the slot's custom numbers. the costume slot isn't known any
// sooner (on_start reads c00), and only a listed slot gets customs_control: the game's own waza_customize
// calls, all 1s, would turn on a custom 1 (Reflect Barrier) for every other slot
unsafe extern "C" fn customs_frame(fighter: &mut L2CFighterCommon) {
    if !VarModule::is_flag(fighter.battle_object, vars::common::instance::CUSTOMS_PENDING) {
        return;
    }
    VarModule::off_flag(fighter.battle_object, vars::common::instance::CUSTOMS_PENDING);
    let registered = match registered(fighter.module_accessor) {
        Some(registered) if !is_custom(fighter.module_accessor, registered.fighter) => registered,
        _ => return
    };
    let slot = fighter.boma().get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    let request = config().custom_slots.iter()
        .find(|request| request.fighter == registered.fighter && request.slot as i32 == slot);
    if let Some(request) = request {
        fighter.global_table[WAZA_CUSTOMIZE_CONTROL].assign(&L2CValue::Ptr(customs_control as *const () as _));
        for special in Special::ALL {
            let wanted = request.numbers[special as usize];
            if registered.custom(special, wanted).is_some() {
                set_custom(fighter, special, wanted);
            }
        }
    }
}

// installs the customs start and frame hooks
pub fn install_customs() {
    smashline::Agent::new("fighter")
        .on_start(customs_start)
        .on_line(smashline::Main, customs_frame)
        .install();
}

// runs vanilla's version of a script. the game's scripts take a Variadic after the agent, which
// smashline's original_acmd leaves out of its type: without one they read whatever is in that register
// and crash
pub unsafe fn vanilla_acmd(agent: &mut smash::lua2cpp::L2CAgentBase, name: &str) {
    let script = smashline::original_acmd(agent, smashline::Hash40::new(name));
    let script: unsafe extern "C" fn(&mut smash::lua2cpp::L2CAgentBase, &mut Variadic) = std::mem::transmute(script);
    script(agent, &mut Variadic::new())
}

// one script of a special with customs: custom_acmd!(agent, Special::Up, "game_specialhi", 2 => a, 3 => b)
// runs a or b while that custom is on. anything else runs vanilla's script, or the one after `_ =>`:
// Divergence's own where it has one, acmd_stub where vanilla has none. Priority::High, so it takes the
// place of any other script of that name on the agent
macro_rules! custom_acmd {
    ($agent:expr, $special:expr, $name:literal, $($number:literal => $custom:expr),+) => {{
        // the game's own script
        unsafe extern "C" fn vanilla(agent: &mut L2CAgentBase) {
            $crate::config::vanilla_acmd(agent, $name)
        }
        $crate::config::custom_acmd!($agent, $special, $name, $($number => $custom),+, _ => vanilla)
    }};
    ($agent:expr, $special:expr, $name:literal, $($number:literal => $custom:expr),+, _ => $usual:expr) => {{
        // the custom script this slot asked for, else the game's
        unsafe extern "C" fn script(agent: &mut L2CAgentBase) {
            match $crate::config::custom_number(agent.module_accessor, $special) {
                $($number => $custom(agent),)+
                _ => $usual(agent)
            }
        }
        $agent.acmd($name, script, Priority::High);
    }};
}

pub(crate) use custom_acmd;

// logs what became of every slot in the config, once all fighters are in
pub fn report_customs() {
    for request in &config().custom_slots {
        let (fighter, slot) = (&request.fighter, request.slot);
        if is_marked(fighter, slot) {
            crate::log(&format!("[Divergence] customs: {} c{:02} is a custom moveset's slot, its customs are ignored", fighter, slot));
            continue;
        }
        let registered = unsafe { REGISTERED.iter().find(|registered| registered.fighter == fighter.as_str()) };
        for special in Special::ALL {
            let number = request.numbers[special as usize];
            if number == 1 {
                continue;
            }
            match registered.and_then(|registered| registered.custom(special, number)) {
                Some(custom) => crate::log(&format!("[Divergence] customs: {} c{:02} {} {} is {}", fighter, slot, Special::NAMES[special as usize], number, custom.name)),
                None => crate::log(&format!("[Divergence] customs: {} c{:02} {} {} isn't ported, it stays default", fighter, slot, Special::NAMES[special as usize], number))
            }
        }
    }
}
