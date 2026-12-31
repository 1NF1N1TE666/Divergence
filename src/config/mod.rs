// claude code: Divergence's player settings, read from sd:/ultimate/divergence/config.toml. three
// tables, one entry per line, and nothing is on unless the file adds it:
// - [modes] adds roster-wide systems: `crit` (always on), `crit.rand` (a coin flip each match) or
//   `crit.rand_solo` (a coin flip too, but only when no other mode came on, and if several rand_solo
//   modes win theirs, one of them is picked evenly). see resolve_modes
//   a mode a player opens (monado_arts) can also take its input: `monado_arts.236_attack_special`, with rand
//   before or after it. no input = guard + special. see src/mode_input.rs
//   aura and witch_time can be held at their weakest, `aura.min` and `witch_time.min`
//   crit and float take perma: `crit.perma` (every hit crits), `float.perma` (no time limit)
//   float takes whose float effect it plays: `float.daisy`, `float.peach.rand` (no name = peach)
//   rand_stats takes when its rolls happen: `rand_stats.match`, `.ko`, or `.refresh` (the same as none)
//   a mode's options and rand go in any order, one of each kind. see ModeOptions
// - [variants] adds divergent variants, by name (marth_reflet). these only count at boot, since
//   Dionysus has to know its clones by then. a variant's slots can take its edits, as in [bases]:
//   `marth_reflet.c02=edit_name`
// - [bases] changes costume slots of the base fighters, any number of them on a line: `mario.c05=01030303.c06=rand`.
//   what a slot takes, more than one by listing it again (`mario.c05=01030303.c05=edit_name`):
//   - Sm4sh custom specials (customs.rs): four numbers of two digits each, or `rand` for random ones each match
//   - a character edit, by name (edits.rs)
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

mod movesets;
mod params;
mod customs;
mod edits;

pub use movesets::*;
pub use params::*;
pub use customs::*;
pub use edits::*;
pub(crate) use customs::custom_acmd;
pub(crate) use edits::edit_acmd;

const FOLDER: &str = "sd:/ultimate/divergence";
const PATH: &str = "sd:/ultimate/divergence/config.toml";

// what a missing file is made with
const EMPTY_FILE: &str = "[modes]\n\n[variants]\n\n[bases]\n";

// the modes in play this match, worked out from [modes] by resolve_modes
#[derive(Clone, Default, Debug)]
pub struct Modes {
    // Lucario's Aura for everyone (fighters/common/src/modes)
    pub aura: Option<Level>,
    // config name monado_arts: Shulk's Monado Arts for everyone but Shulk (fighters/common/src/modes), with
    // the input that opens them
    pub monado_arts: Option<ModeInput>,
    // every fighter's hits slow the foe like Bayonetta's Witch Time (fighters/common/src/modes)
    pub witch_time: Option<Level>,
    // every fighter's hits can crit like Hero's smash attacks (fighters/common/src/modes)
    pub crit: bool,
    // crit's hits don't roll, they all crit
    pub crit_perma: bool,
    // Peach's float for everyone but Peach and Daisy (fighters/common/src/modes), with its effect
    pub float: Option<FloatEffect>,
    // floats don't run out of time, Peach's and Daisy's own too
    pub float_perma: bool,
    // claude code: every non-autolink knockback angle rolled to another (function_hooks/attack.rs, modes)
    pub rand_angle: bool,
    // claude code: every fighter-owned hitbox gets a random collision attribute (function_hooks/attack.rs, modes)
    pub rand_eff: bool,
    // claude code: damage a fighter's hitboxes deal heals that fighter by as much (fighters/common/src/modes)
    pub vampirism: bool,
    // claude code: every fighter's movement stats and weight times a random 0.5 to 2.0, rolled when the word says (fighters/common/src/modes)
    pub rand_stats: Option<StatsRoll>,
    // HDR's turbo mode: an attack that hit can cancel into anything (fighters/common/src/modes)
    pub turbo: bool,
}

// how strong a mode is: by its usual rules, or held at its weakest
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Usual,
    Min
}

// whose float effect the float mode plays
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloatEffect {
    Peach,
    Daisy
}

// claude code: when rand_stats rolls its multipliers
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StatsRoll {
    // each match
    Match,
    // each match and each stock lost
    Ko,
    // each status, the first time it reads the stat
    Refresh
}

// the options a mode's line gives, in any order. the mode takes the ones it knows, one of each kind, so what's left over is
// unknown, listed twice, or contradicts one it took
struct ModeOptions<'a>(Vec<&'a str>);

impl<'a> ModeOptions<'a> {
    // takes the first option `read` can read
    fn take<T>(&mut self, read: impl Fn(&str) -> Option<T>) -> Option<T> {
        let (index, value) = self.0.iter().enumerate().find_map(|(index, text)| read(*text).map(|value| (index, value)))?;
        self.0.remove(index);
        Some(value)
    }

    // takes the first option that's one of these words, for what the word means
    fn take_word<T: Copy>(&mut self, words: &[(&str, T)]) -> Option<T> {
        self.take(|text| words.iter().find(|(word, _)| *word == text).map(|(_, value)| *value))
    }

    // takes the word for a mode's strength
    fn take_level(&mut self) -> Level {
        self.take_word(&[("min", Level::Min)]).unwrap_or(Level::Usual)
    }

    // takes the word that makes a mode's effect permanent, true if it's there
    fn take_perma(&mut self) -> bool {
        self.take_word(&[("perma", true)]).unwrap_or(false)
    }
}

impl Modes {
    // turns a mode on by its config name, with the options its line gives. false for a name that isn't a mode, or options
    // the mode doesn't take
    fn add(&mut self, name: &str, options: &[String]) -> bool {
        let mut options = ModeOptions(options.iter().map(String::as_str).collect());
        match name {
            "aura" => self.aura = Some(options.take_level()),
            "witch_time" => self.witch_time = Some(options.take_level()),
            "crit" => {
                self.crit = true;
                self.crit_perma = options.take_perma();
            }
            "rand_angle" => self.rand_angle = true,
            "rand_eff" => self.rand_eff = true,
            "turbo" => self.turbo = true,
            "vampirism" => self.vampirism = true,
            "float" => {
                let effect = options.take_word(&[("peach", FloatEffect::Peach), ("daisy", FloatEffect::Daisy)]);
                self.float = Some(effect.unwrap_or(FloatEffect::Peach));
                self.float_perma = options.take_perma();
            }
            "rand_stats" => {
                let roll = options.take_word(&[("refresh", StatsRoll::Refresh), ("match", StatsRoll::Match), ("ko", StatsRoll::Ko)]);
                self.rand_stats = Some(roll.unwrap_or(StatsRoll::Refresh));
            }
            "monado_arts" => self.monado_arts = Some(options.take(ModeInput::parse).unwrap_or(ModeInput::DEFAULT)),
            _ => return false
        }
        options.0.is_empty()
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
    // neutral, side, up, down, each 1 to CUSTOM_NUMBERS
    Numbers([u8; 4]),
    Rand
}

#[derive(Clone, Default)]
pub struct Config {
    // the file's lines. a mode, or a slot's customs, listed twice goes by the last one
    mode_rules: BTreeMap<String, (ModeRule, Vec<String>)>,
    variants: Vec<String>,
    customs: BTreeMap<(String, usize), CustomRule>,
    // every edit on every slot, [bases] and [variants] alike
    pub edit_slots: Vec<EditSlot>,
    // this match's rolls
    pub modes: Modes,
    pub custom_slots: Vec<CustomSlot>,
}

// the Sm4sh customs of one slot in [bases]
#[derive(Clone)]
pub struct CustomSlot {
    pub fighter: String,
    pub slot: usize,
    // neutral, side, up, down, each 1 to CUSTOM_NUMBERS
    pub numbers: [u8; 4]
}

// one edit on one slot of a base fighter or a variant
#[derive(Clone, PartialEq)]
pub struct EditSlot {
    pub fighter: String,
    pub slot: usize,
    pub edit: String
}

// costume slots run from c00 to c255
const SLOT_COUNT: usize = 256;

// "c01" -> 1
fn parse_slot(name: &str) -> Option<usize> {
    name.strip_prefix('c')?.parse().ok().filter(|slot| *slot < SLOT_COUNT)
}

// "01011201" -> [1, 1, 12, 1]. always two digits each
fn parse_numbers(text: &str) -> Option<[u8; 4]> {
    if text.len() != 8 || !text.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let numbers: Vec<u8> = text.as_bytes().chunks(2).map(|pair| (pair[0] - b'0') * 10 + pair[1] - b'0').collect();
    let valid = numbers.iter().all(|number| (1..=CUSTOM_NUMBERS as u8).contains(number));
    if valid { numbers.try_into().ok() } else { None }
}

// a random number below `count`, from the console's random number generator
pub fn random_below(count: usize) -> usize {
    let mut bytes = [0u8; 8];
    unsafe { skyline::nn::os::GenerateRandomBytes(bytes.as_mut_ptr(), bytes.len() as u64); }
    (u64::from_le_bytes(bytes) % count as u64) as usize
}

impl Config {
    // reads one line of a table. false if it doesn't read right
    fn add_line(&mut self, table: &str, line: &str) -> bool {
        let parts: Vec<&str> = line.split('.').map(str::trim).collect();
        match (table, parts.as_slice()) {
            ("modes", [name, settings @ ..]) => {
                let mut rule = None;
                let mut options = vec![];
                for setting in settings {
                    match *setting {
                        "rand" if rule.is_none() => rule = Some(ModeRule::Rand),
                        "rand_solo" if rule.is_none() => rule = Some(ModeRule::RandSolo),
                        text => options.push(text.to_string())
                    }
                }
                if !Modes::default().add(name, &options) {
                    return false;
                }
                self.mode_rules.insert(name.to_string(), (rule.unwrap_or(ModeRule::Fixed), options));
            }
            ("variants", [name, settings @ ..]) => {
                self.variants.push(name.to_string());
                self.add_slots(table, name, settings);
            }
            ("bases", [fighter, settings @ ..]) if !settings.is_empty() => self.add_slots(table, fighter, settings),
            _ => return false
        }
        true
    }

    // reads a line's `cxx=...` settings. one that doesn't read right is skipped alone, the rest of the line counts
    fn add_slots(&mut self, table: &str, fighter: &str, settings: &[&str]) {
        for setting in settings {
            if !self.add_slot(table, fighter, setting) {
                // logs a part of the file that was skipped
                crate::log(&format!("[Divergence] config: [{}] {} skipped, it doesn't read right", table, &format!("{}.{}", fighter, setting)));
            }
        }
    }

    // reads one `cxx=...`: customs numbers or rand ([bases] only), or an edit's name. false if it doesn't read right
    fn add_slot(&mut self, table: &str, fighter: &str, setting: &str) -> bool {
        let Some((slot, value)) = setting.split_once('=') else { return false };
        let Some(slot) = parse_slot(slot.trim()) else { return false };
        let value = value.trim();
        let customs = match value {
            "rand" => Some(CustomRule::Rand),
            numbers => parse_numbers(numbers).map(CustomRule::Numbers)
        };
        if let Some(customs) = customs {
            // a variant has no Sm4sh customs
            if table != "bases" {
                return false;
            }
            self.customs.insert((fighter.to_string(), slot), customs);
            return true;
        }
        // an edit's name: lower-case letters, digits and _, a letter first, so it never looks like customs numbers
        if !(value.starts_with(|c: char| c.is_ascii_lowercase())
            && value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')) {
            return false;
        }
        let edit = EditSlot { fighter: fighter.to_string(), slot, edit: value.to_string() };
        if !self.edit_slots.contains(&edit) {
            self.edit_slots.push(edit);
        }
        true
    }

    // fixed modes come on, rand modes on a coin flip each. then, only if none of those came on, every
    // rand_solo mode flips its own coin, and one of the winners is picked evenly
    fn resolve_modes(&mut self) {
        self.modes = Modes::default();
        let mut any = false;
        let mut solo = vec![];
        for (name, (rule, options)) in &self.mode_rules {
            match rule {
                ModeRule::RandSolo => {
                    // true half the time
                    if random_below(2) == 0 {
                        solo.push((name, options));
                    }
                }
                ModeRule::Rand if random_below(2) != 0 => {}
                _ => any |= self.modes.add(name, options)
            }
        }
        if !any && !solo.is_empty() {
            let (name, options) = solo[random_below(solo.len())];
            self.modes.add(name, options);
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
                    CustomRule::Rand => roll_numbers(fighter)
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
                // logs a part of the file that was skipped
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

// reads the file again and rolls again, as a match loads (modes/mod.rs). if the file can't be read, the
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
