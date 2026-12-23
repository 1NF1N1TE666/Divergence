// Character edits: small changes to one fighter or variant, each under a name, on the slots config.toml gives it
use super::*;

// claude code: `mario.c05=fire_feet` in [bases] or `marth_reflet.c02=fire_feet` in [variants] (mod.rs) puts the edit
// fire_feet on that slot. a slot can have several, next to its Sm4sh customs. an SSM's marked slot ignores them, and a
// Dionysus clone only takes its own variant's
//
// a fighter's lib.rs lists its edits, a variant's too, under its own name:
//     const EDITS: &[Edit] = &[
//         Edit { name: "fire_feet", params: &[(hash40("run_speed_max"), 0, Param::Float(2.5))] },
//     ];
//     config::register_edits("mario", EDITS);
//
// what an edit changes:
// - params: its own list, (list, field, value). a fighter_param stat is (stat, 0, value)
// - ACMD: edit_acmd! installs one script that runs the edit's version, or the usual one
// - statuses, opff, hooks: ask has_edit first. not in on_start: the slot isn't known yet there
// - romfs: files under new names (animations, effects, sounds) ship for every slot, and the edit's code plays them.
//   a file that replaces another by path is the same for every match, so config.toml can't move it between slots
pub struct Edit {
    pub name: &'static str,
    pub params: &'static [(u64, u64, Param)]
}

// a fighter or variant with edits
struct RegisteredEdits {
    fighter: &'static str,
    // hash of "fighter_kind_<fighter>", what the game knows a base fighter by
    agent: u64,
    edits: &'static [Edit]
}

static mut EDITS: Vec<RegisteredEdits> = Vec::new();

// a fighter's or variant's edits, from its lib.rs install
pub fn register_edits(fighter: &'static str, edits: &'static [Edit]) {
    unsafe {
        EDITS.retain(|other| other.fighter != fighter);
        EDITS.push(RegisteredEdits { fighter, agent: smash::hash40(&format!("fighter_kind_{}", fighter)), edits });
    }
}

// the names a fighter's edits can be under: its own, and its CSS entry's for the Pokemon and the Aegis
unsafe fn edit_agents(owner: *mut BattleObjectModuleAccessor) -> [u64; 2] {
    let own = (*owner).object().agent_kind_hash.hash;
    let kind = utility::get_kind(&mut *owner);
    if kind == *FIGHTER_KIND_NANA {
        // Nana goes by Popo's name and slots, as in agent() (movesets.rs)
        [smash::hash40("fighter_kind_popo"); 2]
    } else if [*FIGHTER_KIND_PZENIGAME, *FIGHTER_KIND_PFUSHIGISOU, *FIGHTER_KIND_PLIZARDON].contains(&kind) {
        [own, smash::hash40("fighter_kind_ptrainer")]
    } else if [*FIGHTER_KIND_EFLAME, *FIGHTER_KIND_ELIGHT].contains(&kind) {
        [own, smash::hash40("fighter_kind_element")]
    } else {
        [own; 2]
    }
}

// the edits registered for this fighter: a clone's by its variant's name, anyone else's by edit_agents
unsafe fn registered_edits(owner: *mut BattleObjectModuleAccessor) -> impl Iterator<Item = &'static RegisteredEdits> {
    let is_clone = is_clone(owner);
    let variant = if is_clone { crate::fighters::common::divergent_variants::name_of(owner) } else { None };
    let agents = edit_agents(owner);
    EDITS.iter().filter(move |registered| {
        if is_clone { variant.map_or(false, |variant| registered.fighter == variant) } else { agents.contains(&registered.agent) }
    })
}

// the registered edits on this fighter's slot
unsafe fn slot_edits(owner: *mut BattleObjectModuleAccessor) -> impl Iterator<Item = &'static Edit> {
    let slot = (*owner).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR) as usize;
    registered_edits(owner)
        .filter(move |registered| !is_marked(registered.fighter, slot))
        .flat_map(move |registered| {
            config().edit_slots.iter()
                .filter(move |request| request.slot == slot && request.fighter == registered.fighter)
                .filter_map(move |request| registered.edits.iter().find(|edit| edit.name == request.edit))
        })
}

// true when this fighter, or the fighter that owns this weapon, has the edit on its slot
pub unsafe fn has_edit(boma: *mut BattleObjectModuleAccessor, name: &str) -> bool {
    if config().edit_slots.is_empty() {
        return false;
    }
    fighter_of(boma).map_or(false, |owner| slot_edits(owner).any(|edit| edit.name == name))
}

// has_edit for an edit with an opposite (no_limit and perma_limit): when a slot has both, the opposite wins
pub unsafe fn has_lone_edit(boma: *mut BattleObjectModuleAccessor, name: &str, opposite: &str) -> bool {
    has_edit(boma, name) && !has_edit(boma, opposite)
}

// false before GO!, where the HUD isn't up to hear about a change, and while the fighter is out of play
pub unsafe fn is_in_play(boma: *mut BattleObjectModuleAccessor) -> bool {
    sv_information::is_ready_go() && !(*boma).is_status_one_of(&[
        *FIGHTER_STATUS_KIND_ENTRY,
        *FIGHTER_STATUS_KIND_DEAD,
        *FIGHTER_STATUS_KIND_REBIRTH,
        *FIGHTER_STATUS_KIND_STANDBY
    ])
}

// has_edit for an edit that turns a state on: only while the fighter is in play
pub unsafe fn has_live_edit(boma: *mut BattleObjectModuleAccessor, name: &str) -> bool {
    has_edit(boma, name) && is_in_play(boma)
}

// the value this fighter's edits give a param, if any (slot_param, params.rs)
pub unsafe fn edit_param(owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<Param> {
    if config().edit_slots.is_empty() {
        return None;
    }
    slot_edits(owner)
        .flat_map(|edit| edit.params)
        .find(|(list, field, _)| *list == param_type && *field == param_hash)
        .map(|(_, _, value)| *value)
}

// true when an edit on this fighter's slot changes params
pub unsafe fn has_edit_params(owner: *mut BattleObjectModuleAccessor) -> bool {
    !config().edit_slots.is_empty() && slot_edits(owner).any(|edit| !edit.params.is_empty())
}

// one script with edits: edit_acmd!(agent, "game_attacks3", "fire_feet" => a, "ice_feet" => b) runs a or b on a slot
// with that edit (the first listed, if it has both). anything else runs vanilla's script, or the one after `_ =>`:
// Divergence's own where it has one, acmd_stub where vanilla has none. it takes the place of any other script of that
// name on the agent, custom_acmd!'s too: a script a Sm4sh custom also changes needs the custom's after `_ =>`
macro_rules! edit_acmd {
    ($agent:expr, $name:literal, $($edit:literal => $script:expr),+) => {{
        // the game's own script
        unsafe extern "C" fn vanilla(agent: &mut L2CAgentBase) {
            $crate::config::vanilla_acmd(agent, $name)
        }
        $crate::config::edit_acmd!($agent, $name, $($edit => $script),+, _ => vanilla)
    }};
    ($agent:expr, $name:literal, $($edit:literal => $script:expr),+, _ => $usual:expr) => {{
        // the script of the edit on this slot, else the usual one
        unsafe extern "C" fn script(agent: &mut L2CAgentBase) {
            $(if $crate::config::has_edit(agent.module_accessor, $edit) {
                return $script(agent);
            })+
            $usual(agent)
        }
        $agent.acmd($name, script, Priority::High);
    }};
}

pub(crate) use edit_acmd;

// logs what became of every edit in the config, once all fighters are in
pub fn report_edits() {
    for EditSlot { fighter, slot, edit } in &config().edit_slots {
        let exists = unsafe {
            EDITS.iter().any(|registered| registered.fighter == fighter.as_str() && registered.edits.iter().any(|other| other.name == edit.as_str()))
        };
        let result = if is_marked(fighter, *slot) {
            "is ignored, a custom moveset has the slot"
        } else if exists {
            "is on"
        } else {
            "doesn't exist, it's ignored"
        };
        crate::log(&format!("[Divergence] edits: {} c{:02} {} {}", fighter, slot, edit, result));
    }
}
