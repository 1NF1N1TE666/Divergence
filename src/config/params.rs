// claude code: params per fighter and slot, handed out by the get_param hooks (function_hooks/get_param.rs). ARCropolis
// patches a param file for every slot, and the game reads a Sm4sh custom's own row of only four lists (customs.rs), so
// the rest go through here. Ultimate S and SSBEXO slot params through the same hooks (via lib_paramconfig); here the
// romfs prcxml stays the source
use super::*;

#[derive(Clone, Copy)]
pub enum Param {
    Int(i32),
    Float(f32),
    // the game's own value: lets a ParamOverride skip a custom's row
    Vanilla
}

// (list, field) -> value
type ParamMap = HashMap<(u64, u64), Param>;

// (list, field) -> the special they belong to, and the value for each number, 1 first
type RowMap = HashMap<(u64, u64), (Special, [Option<Param>; CUSTOM_NUMBERS])>;

// a fighter's rows of its Sm4sh customs that the game doesn't read by itself
struct FighterParams {
    kind: i32,
    fighter: &'static str,
    rows: RowMap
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

// reads a prcxml into params: every int and float in a top-level struct, or in one row of a top-level list (index 1
// and up, a custom's). anything nested deeper is skipped
fn parse_prcxml(text: &str, row: &str) -> ParamMap {
    let mut params = ParamMap::new();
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
            let Some(group) = group.filter(|_| active) else { continue };
            let Some(field) = prc_attribute(line, "hash").and_then(prc_hash) else { continue };
            let Some(value) = line.split('>').nth(1).and_then(|rest| rest.split('<').next()).map(str::trim) else { continue };
            let param = if line.starts_with("<float ") {
                value.parse::<f32>().ok().map(Param::Float)
            } else {
                value.parse::<i32>().ok().map(Param::Int)
            };
            if let Some(param) = param {
                params.insert((group, field), param);
            }
        }
    }
    params
}

// registers the rows of a fighter's Sm4sh customs, from the lists each special owns: row 1 for number 2, row 2 for 3
// and so on
pub fn custom_params(kind: i32, fighter: &'static str, lists: &[(&str, Special)], vl: &str) {
    let mut rows = RowMap::new();
    for row in 1..CUSTOM_NUMBERS {
        let params = parse_prcxml(vl, &row.to_string());
        for (list, special) in lists {
            let list = smash::hash40(list);
            for (key, value) in params.iter().filter(|((group, _), _)| *group == list) {
                rows.entry(*key).or_insert((*special, [None; CUSTOM_NUMBERS])).1[row] = Some(*value);
            }
        }
    }
    unsafe {
        PARAMS.retain(|params| params.kind != kind);
        PARAMS.push(FighterParams { kind, fighter, rows });
    }
}

// claude code: Cloud's Limit, Joker's Arsene and Sora's spells. the game plays them as custom numbers, each with its own
// row in vl.prc. here their values are in the fighter's params.rs instead, and those rows are zeros in romfs, free for
// Sm4sh customs like any other fighter's
//
// the game's number still says which one is on (its own code asks "is it 0?" for "is Arsene out?"), so it can't hold a
// custom: that's a number of Divergence's own, in VarModule (STANCE_CUSTOM_N, read by custom_number in customs.rs). since
// the game won't read these fighters' custom rows by itself, their custom_params call lists param_special_* too
//
// number: the game's, from 1. custom: 1 for the usual special. a custom with its own Limit version adds a Stance with
// its number, holding only what differs
pub struct Stance {
    pub number: i32,
    pub custom: u8,
    pub params: &'static [(u64, u64, Param)]
}

static mut STANCES: Vec<(i32, i32, u8, ParamMap)> = Vec::new();

// registers a fighter's stances
pub fn stance_params(kind: i32, stances: &[Stance]) {
    unsafe {
        STANCES.retain(|(other, _, _, _)| *other != kind);
        for stance in stances {
            let params = stance.params.iter().map(|(list, field, value)| ((*list, *field), *value)).collect();
            STANCES.push((kind, stance.number, stance.custom, params));
        }
    }
}

// the value of the stance that's on, if this is one of its params. on every slot, a custom moveset's too: the row the
// game would read is zeros. Kirby's copied neutral reads the copied fighter's rows, so it comes here as well
unsafe fn stance_param(owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    let number = |special: Special| (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_CUSTOMIZE_SPECIAL_N_NO + special as i32);
    stance_value(owner, number, param_type, param_hash)
}

// the same for a stance picked by the caller, from its special
pub unsafe fn stance_value(owner: *mut BattleObjectModuleAccessor, number: impl Fn(Special) -> i32, param_type: u64, param_hash: u64) -> Option<Param> {
    let special = match param_type {
        PARAM_SPECIAL_N => Special::Neutral,
        PARAM_SPECIAL_S => Special::Side,
        PARAM_SPECIAL_HI => Special::Up,
        PARAM_SPECIAL_LW => Special::Down,
        _ => return None
    };
    let mut kind = utility::get_kind(&mut *owner);
    if kind == *FIGHTER_KIND_KIRBY && param_type == PARAM_SPECIAL_N {
        kind = (*owner).get_int(*FIGHTER_KIRBY_INSTANCE_WORK_ID_INT_COPY_CHARA);
    }
    if !STANCES.iter().any(|(other, _, _, _)| *other == kind) {
        return None;
    }
    let number = number(special);
    let value = |custom: u8| STANCES.iter()
        .find(|(other, stance, own, _)| *other == kind && *stance == number && *own == custom)
        .and_then(|(_, _, _, params)| params.get(&(param_type, param_hash)).copied());
    value(custom_number(owner, special)).or_else(|| value(1))
}

// true for a fighter whose custom numbers are the game's own stances (stance_params)
pub unsafe fn has_stances(fighter: *mut BattleObjectModuleAccessor) -> bool {
    let kind = utility::get_kind(&mut *fighter);
    STANCES.iter().any(|(other, _, _, _)| *other == kind)
}

// true when this fighter's kind registered params, or an edit on its slot has some
pub unsafe fn has_params(fighter: *mut BattleObjectModuleAccessor) -> bool {
    let kind = utility::get_kind(&mut *fighter);
    PARAMS.iter().any(|params| params.kind == kind) || has_edit_params(fighter)
}

// Divergence's value for this param, if the fighter (or the weapon's owner) has one and isn't on a custom
// moveset's slot: its override's, then its slot's edits', its stance's, then its customs'
pub unsafe fn slot_param(boma: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if PARAMS.is_empty() && STANCES.is_empty() && OVERRIDES.is_empty() && config().edit_slots.is_empty() {
        return None;
    }
    let owner = fighter_of(boma)?;
    if let Some(value) = param_override(boma, owner, param_type, param_hash) {
        return Some(value);
    }
    if let Some(value) = edit_param(owner, param_type, param_hash) {
        return Some(value);
    }
    if let Some(value) = stance_param(owner, param_type, param_hash) {
        return Some(value);
    }
    let kind = utility::get_kind(&mut *owner);
    let params = PARAMS.iter().find(|params| params.kind == kind)?;
    let (special, values) = params.rows.get(&(param_type, param_hash))?;
    let value = (*values.get(custom_number(owner, *special) as usize - 1)?)?;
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

const PARAM_SPECIAL_N: u64 = smash::hash40("param_special_n");
const PARAM_SPECIAL_S: u64 = smash::hash40("param_special_s");
const PARAM_SPECIAL_HI: u64 = smash::hash40("param_special_hi");
const PARAM_SPECIAL_LW: u64 = smash::hash40("param_special_lw");
const PARAM_BLASTER_BULLET: u64 = smash::hash40("param_blaster_bullet");
const BLASTER_SHOOT_SPEED: u64 = smash::hash40("blaster_shoot_speed");
const BLASTER_SHOOT_X: u64 = smash::hash40("blaster_shoot_x");
const BLASTER_AIR_SHOOT_X: u64 = smash::hash40("blaster_air_shoot_x");
const BLASTER_SHOOT_Y: u64 = smash::hash40("blaster_shoot_y");
const BLASTER_AIR_SHOOT_Y: u64 = smash::hash40("blaster_air_shoot_y");
const FLY: u64 = smash::hash40("fly");
const FLY_THROW_B: u64 = smash::hash40("fly_throw_b");
const FLY_THROW_HI: u64 = smash::hash40("fly_throw_hi");
const FLY_THROW_LW: u64 = smash::hash40("fly_throw_lw");

// a ParamOverride for Fox and Falco: a throw's laser is the same article as Blaster's and takes its speed from
// Blaster's own params, so it would take the custom Blaster's length and speed. it keeps the game's
pub unsafe fn vanilla_throw_lasers(boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if param_type != PARAM_SPECIAL_N && param_type != PARAM_BLASTER_BULLET {
        return None;
    }
    let throwing = StatusModule::status_kind(owner) == *FIGHTER_STATUS_KIND_THROW;
    // the game reads the custom's row of param_special_n by itself, so the first row's numbers are spelled out
    if param_type == PARAM_SPECIAL_N {
        if !throwing {
            return None;
        }
        let is_fox = utility::get_kind(&mut *owner) == *FIGHTER_KIND_FOX;
        return match param_hash {
            BLASTER_SHOOT_SPEED => Some(Param::Float(if is_fox { 7.0 } else { 4.6 })),
            BLASTER_SHOOT_X | BLASTER_AIR_SHOOT_X => Some(Param::Float(6.0)),
            BLASTER_SHOOT_Y | BLASTER_AIR_SHOOT_Y => Some(Param::Float(if is_fox { 1.2 } else { 1.0 })),
            _ => None
        };
    }
    if utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_WEAPON {
        return None;
    }
    let is_throw = match MotionModule::motion_kind(boma) {
        FLY => false,
        FLY_THROW_B | FLY_THROW_HI | FLY_THROW_LW => true,
        // still being made, no animation yet
        _ => throwing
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
