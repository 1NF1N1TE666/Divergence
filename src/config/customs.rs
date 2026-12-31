// Sm4sh custom specials: which ones a slot plays, and the status, ACMD and param switches behind them
use super::*;

// claude code: Sm4sh custom specials, chosen per costume slot in config.toml ([bases],
// mod.rs). a slot's four numbers, two digits each (01 to 15), are neutral, side, up and down: 1 is the Divergence special, 2
// and 3 the fighter's two Sm4sh customs, 4 to 15 extra ones the game never had. a number nobody has
// ported yet stays 1, so a slot is free to ask for anything. an SSM's marked slot and a Dionysus clone (movesets.rs) ignore their customs: the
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
//   fills rows 1 and 2, whole, since vanilla leaves them zeros). vanilla has rows 0 to 3, and the game
//   makes as many as the file has: a custom numbered 5 or more adds its row and every one before it, whole.
//   a number whose row is missing crashes, or reads junk. the game reads that row by itself, but
//   only in param_special_n, _s, _hi and _lw. any other list (an article's, a reflector's) always gives
//   row 0, so slot_param hands out those rows, read from the same romfs file when the plugin
//   is built (custom_params, params.rs)
// - statuses: Custom::statuses, called from the control function, swaps them with custom_status
//
// to port one, the fighter's lib.rs lists its customs:
//     config::register_customs(*FIGHTER_KIND_EXAMPLE, "example", CUSTOMS);
//     config::custom_params(*FIGHTER_KIND_EXAMPLE, "example", &[("param_example", Special::Neutral)], include_str!("../../../romfs/fighter/example/param/vl.prcxml"));
// (no custom_params call when its customs only change param_special_n, _s, _hi and _lw)
// Cloud, Joker and Sora use the numbers for Limit, Arsene and the spells: they call stance_params too (params.rs)
// and its scripts (the fighter's or an article's) go on its usual agents with custom_acmd!

// the highest number a special can have: two digits in the config. the game itself has no limit
pub const CUSTOM_NUMBERS: usize = 15;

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

// one ported custom. number: 2 to CUSTOM_NUMBERS, as in the config (1 only for a fighter whose custom 1 isn't its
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

// random numbers for a `rand` slot: each special evenly picks 1 or one of the customs ported for it
pub fn roll_numbers(fighter: &str) -> [u8; 4] {
    let registered = unsafe { REGISTERED.iter().find(|registered| registered.fighter == fighter) };
    Special::ALL.map(|special| {
        let mut numbers = vec![1];
        if let Some(registered) = registered {
            numbers.extend(registered.customs.iter().filter(|custom| custom.special == special && custom.number > 1).map(|custom| custom.number));
        }
        numbers[random_below(numbers.len())]
    })
}

// the customs registration for this fighter's kind, if any
unsafe fn registered(fighter: *mut BattleObjectModuleAccessor) -> Option<&'static Registered> {
    let kind = utility::get_kind(&mut *fighter);
    REGISTERED.iter().find(|registered| registered.kind == kind)
}

// this fighter's customs in [bases], unless a custom moveset owns its slot
unsafe fn request_of(fighter: *mut BattleObjectModuleAccessor) -> Option<&'static CustomSlot> {
    let registered = registered(fighter)?;
    if is_custom(fighter, registered.fighter) {
        return None;
    }
    let slot = (*fighter).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    config().custom_slots.iter().find(|request| request.fighter == registered.fighter && request.slot as i32 == slot)
}

// claude code: true when this fighter, or the fighter that owns this weapon, has customs for its costume
// slot in [bases] and they are on (a ported fighter, not a custom moveset's slot). custom_number
// answers 1 both for "no config" and "custom 1 picked"; a fighter whose custom 1 differs from its
// Divergence special (Palutena: Sm4sh's side B, Reflect Barrier, in place of Explosive Flame) asks this
pub unsafe fn has_customs(boma: *mut BattleObjectModuleAccessor) -> bool {
    fighter_of(boma).and_then(|owner| request_of(owner)).is_some()
}

// which custom this fighter, or the fighter that owns this weapon, plays for a special (1 = the usual).
// 1 for any fighter without ported customs
pub unsafe fn custom_number(boma: *mut BattleObjectModuleAccessor, special: Special) -> u8 {
    let owner = match fighter_of(boma) {
        Some(owner) if registered(owner).is_some() => owner,
        _ => return 1
    };
    // the game's number is a stance on these (stance_params, params.rs)
    if has_stances(owner) {
        return VarModule::get_int((*owner).object(), vars::common::instance::STANCE_CUSTOM_N + special as i32) as u8 + 1;
    }
    let number = (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_CUSTOMIZE_SPECIAL_N_NO + special as i32);
    number.max(0) as u8 + 1
}

// the number config.toml gives this fighter's special, 1 if none. unlike custom_number, the game can't have changed it
pub unsafe fn picked_number(fighter: *mut BattleObjectModuleAccessor, special: Special) -> u8 {
    match (registered(fighter), request_of(fighter)) {
        (Some(registered), Some(request)) if registered.custom(special, request.numbers[special as usize]).is_some() => request.numbers[special as usize],
        _ => 1
    }
}

// the number config.toml gives a costume slot's special, 0 on a slot without customs. for code that runs before the
// fighter exists
pub fn slot_number(kind: i32, slot: usize, special: Special) -> u8 {
    let Some(registered) = (unsafe { REGISTERED.iter().find(|registered| registered.kind == kind) }) else { return 0 };
    if is_marked(registered.fighter, slot) {
        return 0;
    }
    config().custom_slots.iter()
        .find(|request| request.fighter == registered.fighter && request.slot as usize == slot)
        .map(|request| request.numbers[special as usize])
        .map_or(0, |number| if registered.custom(special, number).is_some() { number } else { 1 })
}

// the game's waza_customize, at the same place in 13.0.4 and 13.0.5
#[skyline::from_offset(0x6dd2a0)]
fn waza_customize(lua_module: u64, status: i32, customize_to: i32);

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

// gives a swapped line the script it had, or none if it had none
unsafe fn put_back(fighter: &mut L2CFighterCommon, swapped: &Swapped) {
    if swapped.original.val_type == smash::lib::L2CValueType::Pointer {
        fighter.sv_set_status_func(swapped.status.into(), swapped.line.into(), &mut *(swapped.original.get_ptr() as *mut skyline::libc::c_void));
    } else {
        fighter.sv_delete_status_func(&swapped.status.into(), &swapped.line.into());
    }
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

// claude code: for Custom::statuses. a special that is a new status of its own: `pre`, `main` and `end` are the custom's,
// and every other script the status had does nothing
pub unsafe fn own_status(fighter: &mut L2CFighterCommon, special: Special, status: i32, pre: *const (), main: *const (), end: *const ()) {
    for line in status_lines() {
        let current = fighter.sv_get_status_func(&status.into(), &line.into());
        if line == *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE {
            custom_status(fighter, special, status, line, pre);
        } else if line == *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN {
            custom_status(fighter, special, status, line, main);
        } else if line == *LUA_SCRIPT_STATUS_FUNC_STATUS_END {
            custom_status(fighter, special, status, line, end);
        } else if current.val_type == smash::lib::L2CValueType::Pointer {
            custom_status(fighter, special, status, line, no_status_script as *const ());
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
    let number = (to - special as i32 * 4 + 1) as u8;
    apply_statuses(fighter, special, number);
    0.into()
}

// puts back the statuses of the custom this special had, and swaps in the new one's
unsafe fn apply_statuses(fighter: &mut L2CFighterCommon, special: Special, number: u8) {
    let object = (*fighter.battle_object).battle_object_id;
    // the newest swap first, so a script swapped twice ends on its first original
    while let Some(index) = SWAPPED.iter().rposition(|swapped| swapped.object == object && swapped.special == special) {
        let swapped = SWAPPED.remove(index);
        put_back(fighter, &swapped);
    }
    let custom = registered(fighter.module_accessor).and_then(|registered| registered.custom(special, number));
    if let Some(custom) = custom {
        crate::log(&format!("[Divergence] customs: object {:#x} {} -> {:02} ({})", object, Special::NAMES[special as usize], number, custom.name));
    }
    if let Some(statuses) = custom.and_then(|custom| custom.statuses) {
        statuses(fighter);
    }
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
        put_back(fighter, &swapped);
    }
    if restored + dropped > 0 {
        crate::log(&format!("[Divergence] customs: {} start, {} swapped scripts put back, {} stale dropped", registered.fighter, restored, dropped));
    }
    for special in Special::ALL {
        VarModule::set_int(fighter.battle_object, vars::common::instance::STANCE_CUSTOM_N + special as i32, 0);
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
    let (Some(registered), Some(request)) = (registered(fighter.module_accessor), request_of(fighter.module_accessor)) else { return };
    // the game's number is this fighter's stance, so its customs go by Divergence's own
    if has_stances(fighter.module_accessor) {
        for special in Special::ALL {
            let wanted = request.numbers[special as usize];
            if registered.custom(special, wanted).is_some() {
                VarModule::set_int(fighter.battle_object, vars::common::instance::STANCE_CUSTOM_N + special as i32, wanted as i32 - 1);
                apply_statuses(fighter, special, wanted);
            }
        }
        return;
    }
    fighter.global_table[WAZA_CUSTOMIZE_CONTROL].assign(&L2CValue::Ptr(customs_control as *const () as _));
    for special in Special::ALL {
        let wanted = request.numbers[special as usize];
        if registered.custom(special, wanted).is_some() {
            // switches a special to one of its customs, or back to 1
            let boma = fighter.module_accessor;
            let lua_module = *(boma as *mut u64).add(0x190 / 8);
            let customize_to = special as i32 * 4 + wanted as i32 - 1;
            waza_customize(lua_module, *FIGHTER_STATUS_KIND_SPECIAL_N + special as i32, customize_to);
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
                Some(custom) => crate::log(&format!("[Divergence] customs: {} c{:02} {} {:02} is {}", fighter, slot, Special::NAMES[special as usize], number, custom.name)),
                None => crate::log(&format!("[Divergence] customs: {} c{:02} {} {:02} isn't ported, it stays default", fighter, slot, Special::NAMES[special as usize], number))
            }
        }
    }
}
