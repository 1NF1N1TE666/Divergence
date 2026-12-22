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

// a fighter's rows of its Sm4sh customs that the game doesn't read by itself: (list, field) -> the special they belong
// to, and the value for custom 2 and custom 3
struct FighterParams {
    kind: i32,
    fighter: &'static str,
    customs: HashMap<(u64, u64), (Special, [Option<Param>; 2])>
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

// reads a prcxml into params: every int and float in a top-level struct, or in one row of a top-level list (index 1 or
// 2, a custom's). anything nested deeper is skipped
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
pub fn custom_params(kind: i32, fighter: &'static str, lists: &[(&str, Special)], vl: &str) {
    let mut customs = HashMap::new();
    for (index, row) in ["1", "2"].iter().enumerate() {
        let params = parse_prcxml(vl, row);
        for (list, special) in lists {
            let list = smash::hash40(list);
            for (key, value) in params.iter().filter(|((group, _), _)| *group == list) {
                customs.entry(*key).or_insert((*special, [None; 2])).1[index] = Some(*value);
            }
        }
    }
    unsafe {
        PARAMS.retain(|params| params.kind != kind);
        PARAMS.push(FighterParams { kind, fighter, customs });
    }
}

// true when this fighter's kind registered params, or an edit on its slot has some
pub unsafe fn has_params(fighter: *mut BattleObjectModuleAccessor) -> bool {
    let kind = utility::get_kind(&mut *fighter);
    PARAMS.iter().any(|params| params.kind == kind) || has_edit_params(fighter)
}

// Divergence's value for this param, if the fighter (or the weapon's owner) has one and isn't on a custom
// moveset's slot: its override's, then its slot's edits', then its customs'
pub unsafe fn slot_param(boma: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if PARAMS.is_empty() && OVERRIDES.is_empty() && config().edit_slots.is_empty() {
        return None;
    }
    let owner = fighter_of(boma)?;
    if let Some(value) = param_override(boma, owner, param_type, param_hash) {
        return Some(value);
    }
    if let Some(value) = edit_param(owner, param_type, param_hash) {
        return Some(value);
    }
    let kind = utility::get_kind(&mut *owner);
    let params = PARAMS.iter().find(|params| params.kind == kind)?;
    let (special, values) = params.customs.get(&(param_type, param_hash))?;
    let value = match custom_number(owner, *special) {
        2 => values[0],
        3 => values[1],
        _ => None
    }?;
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
