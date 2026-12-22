// which slots Divergence's fighter edits stay off: single-slot movesets (SSMs) and Dionysus clones
use super::*;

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
            crate::hud_outlines::scan(&folder.path());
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
pub unsafe fn is_clone(fighter: *mut BattleObjectModuleAccessor) -> bool {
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
