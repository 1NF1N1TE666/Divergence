// claude code: gauges that custom movesets add to the damage card. a moveset that ships its own
// ui/layout/info/info_melee/info_melee/layout.arc (Potemkin's tension gauge) puts a Part pane in
// info_melee_lct_player_00 that vanilla doesn't have. at boot, while the moveset scan runs, this reads that
// archive and keeps the highest top edge (card units) of those new parts, per fighter folder and slot, so
// the monado arts HUD (fighters/common/src/modes.rs) can sit above it. the top is worked out the way the
// divergence skill's studies/monado-hud/scripts/gauge_tops.py does it: the part's y plus its own visible
// panes' top edges (alpha-0 flash panes skipped), times the part's scale.
// only the archive's header and the bflyt files it needs are read, never the whole (Potemkin's is 29 MB)
use std::collections::HashMap;
use std::convert::TryInto;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

const ARC: &str = "ui/layout/info/info_melee/info_melee/layout.arc";
const PLAYER: &str = "blyt/info_melee_lct_player_00.bflyt";
// the Part panes vanilla's info_melee_lct_player_00 has
const VANILLA_PARTS: [&str; 16] = [
    "set_parts_villager", "limit", "ko", "demon", "magic", "ink", "monad", "jack", "pickel", "trail",
    "sp_00", "sp_01", "sp_02", "sp_03", "set_parts_message_00", "brave",
];

// (fighter folder name, slot) -> top
static TOPS: Mutex<Vec<(String, usize, f32)>> = Mutex::new(Vec::new());

// little-endian u16 at `at`
fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

// little-endian u32 at `at`
fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

// little-endian f32 at `at`
fn f32_at(data: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

// a SARC archive's file names and where each sits in the file
struct Sarc {
    file: File,
    files: HashMap<String, (u64, usize)>,
}

impl Sarc {
    // opens a SARC archive, reading only its header and file table
    fn open(path: &Path) -> Option<Sarc> {
        let mut file = File::open(path).ok()?;
        let mut head = [0u8; 0x14];
        file.read_exact(&mut head).ok()?;
        if &head[..4] != b"SARC" || head[6..8] != [0xFF, 0xFE] {
            return None;
        }
        let data_offset = u32_at(&head, 0x0C)? as usize;
        // everything before the file data: SFAT nodes and SFNT names
        let mut table = vec![0u8; data_offset];
        file.seek(SeekFrom::Start(0)).ok()?;
        file.read_exact(&mut table).ok()?;
        let sfat = u16_at(&table, 4)? as usize;
        if table.get(sfat..sfat + 4)? != b"SFAT" {
            return None;
        }
        let nodes = u16_at(&table, sfat + 6)? as usize;
        let first = sfat + u16_at(&table, sfat + 4)? as usize;
        let names = first + nodes * 16 + 8;
        let mut files = HashMap::new();
        for index in 0..nodes {
            let node = first + index * 16;
            let attributes = u32_at(&table, node + 4)?;
            if attributes & 0x0100_0000 == 0 {
                continue;
            }
            let start = names + (attributes & 0xFFFF) as usize * 4;
            let end = start + table.get(start..)?.iter().position(|byte| *byte == 0)?;
            let name = String::from_utf8_lossy(&table[start..end]).into_owned();
            let (from, to) = (u32_at(&table, node + 8)? as u64, u32_at(&table, node + 12)? as usize);
            files.insert(name, (data_offset as u64 + from, to - from as usize));
        }
        Some(Sarc { file, files })
    }

    // one file's bytes out of the archive
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let (at, size) = *self.files.get(name)?;
        let mut data = vec![0u8; size];
        self.file.seek(SeekFrom::Start(at)).ok()?;
        self.file.read_exact(&mut data).ok()?;
        Some(data)
    }
}

// a bflyt's sections, each with its 8-byte header
fn sections(flyt: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    if flyt.get(..4) != Some(b"FLYT") {
        return out;
    }
    let (Some(header), Some(count)) = (u16_at(flyt, 6), u16_at(flyt, 0x10)) else { return out };
    let mut at = header as usize;
    for _ in 0..count {
        let Some(size) = u32_at(flyt, at + 4) else { break };
        let Some(section) = flyt.get(at..at + size as usize) else { break };
        out.push(section);
        at += size as usize;
    }
    out
}

// a pane section: name, y, scale y, height, visible flag, alpha
struct Pane {
    name: String,
    y: f32,
    scale_y: f32,
    height: f32,
    width: f32,
    visible: bool,
    alpha: u8,
}

// a pane section's name, position and size
fn pane(section: &[u8]) -> Option<Pane> {
    let name = section.get(12..36)?;
    let end = name.iter().position(|byte| *byte == 0).unwrap_or(name.len());
    Some(Pane {
        name: String::from_utf8_lossy(&name[..end]).into_owned(),
        y: f32_at(section, 8 + 0x28)?,
        scale_y: f32_at(section, 8 + 0x40)?,
        width: f32_at(section, 8 + 0x44)?,
        height: f32_at(section, 8 + 0x48)?,
        visible: section[8] & 1 != 0,
        alpha: section[10],
    })
}

const PANE_KINDS: [&[u8]; 5] = [b"pan1", b"pic1", b"txt1", b"wnd1", b"prt1"];

// the top edge of a part's visible drawn panes, in the part's own units
fn part_top(flyt: &[u8]) -> Option<f32> {
    // (y, scale, visible) of each open parent
    let mut stack = vec![(0.0f32, 1.0f32, true)];
    let mut last = (0.0, 1.0, true);
    let mut best: Option<f32> = None;
    for section in sections(flyt) {
        let kind = &section[..4];
        if kind == b"pas1" {
            stack.push(last);
        } else if kind == b"pae1" {
            stack.pop();
        } else if PANE_KINDS.contains(&kind) {
            let Some(pane) = pane(section) else { continue };
            let &(parent_y, parent_scale, parent_visible) = stack.last()?;
            let y = parent_y + pane.y * parent_scale;
            let drawn = parent_visible && pane.visible && pane.name != "RootPane" && pane.alpha > 0;
            last = (y, parent_scale * pane.scale_y, parent_visible && pane.visible);
            if drawn && kind != b"pan1" && pane.width * pane.height > 0.0 {
                let top = y + pane.height * parent_scale * pane.scale_y / 2.0;
                best = Some(best.map_or(top, |best: f32| best.max(top)));
            }
        }
    }
    best
}

// the highest top of the parts this archive adds, card units
fn added_top(path: &Path) -> Option<f32> {
    let mut sarc = Sarc::open(path)?;
    let player = sarc.read(PLAYER)?;
    let mut best: Option<f32> = None;
    for section in sections(&player) {
        if &section[..4] != b"prt1" {
            continue;
        }
        let Some(part) = pane(section) else { continue };
        if VANILLA_PARTS.contains(&part.name.as_str()) {
            continue;
        }
        let plain = format!("info_melee_lct_{}.bflyt", part.name);
        let first = format!("info_melee_lct_{}_00.bflyt", part.name);
        let Some(source) = sarc.files.keys()
            .find(|name| name.starts_with("blyt/") && (name.ends_with(&plain) || name.ends_with(&first)))
            .cloned() else { continue };
        let Some(top) = sarc.read(&source).and_then(|flyt| part_top(&flyt)) else { continue };
        let top = part.y + part.scale_y * top;
        crate::log(&format!("[Divergence] {}: part {} reaches y {:.1} on the damage card", path.display(), part.name, top));
        best = Some(best.map_or(top, |best: f32| best.max(top)));
    }
    best
}

// the moveset scan (config::scan_movesets) found `fighter` slots `slots` in mod folder `folder`
pub fn scan(folder: &Path, fighter: &str, slots: &[usize]) {
    let path = folder.join(ARC);
    if !path.exists() {
        return;
    }
    let Some(top) = added_top(&path) else { return };
    if let Ok(mut tops) = TOPS.lock() {
        tops.extend(slots.iter().map(|slot| (fighter.to_string(), *slot, top)));
    }
}

// the top of the gauge a custom moveset added for this fighter folder and slot
pub fn added_gauge_top(fighter: &str, slot: usize) -> Option<f32> {
    TOPS.lock().ok()?.iter().find(|(name, at, _)| name == fighter && *at == slot).map(|(.., top)| *top)
}

// a fighter kind's folder name under fighter/ (the name the moveset scan keys by)
fn folder_name(kind: i32) -> Option<&'static str> {
    use smash::lib::lua_const::*;
    let names: [(i32, &'static str); 89] = [
        (*FIGHTER_KIND_BAYONETTA, "bayonetta"),
        (*FIGHTER_KIND_BRAVE, "brave"),
        (*FIGHTER_KIND_BUDDY, "buddy"),
        (*FIGHTER_KIND_CAPTAIN, "captain"),
        (*FIGHTER_KIND_CHROM, "chrom"),
        (*FIGHTER_KIND_DAISY, "daisy"),
        (*FIGHTER_KIND_DEDEDE, "dedede"),
        (*FIGHTER_KIND_DEMON, "demon"),
        (*FIGHTER_KIND_DIDDY, "diddy"),
        (*FIGHTER_KIND_DOLLY, "dolly"),
        (*FIGHTER_KIND_DONKEY, "donkey"),
        (*FIGHTER_KIND_DUCKHUNT, "duckhunt"),
        (*FIGHTER_KIND_EDGE, "edge"),
        (*FIGHTER_KIND_EFLAME, "eflame"),
        (*FIGHTER_KIND_ELIGHT, "elight"),
        (*FIGHTER_KIND_FALCO, "falco"),
        (*FIGHTER_KIND_FOX, "fox"),
        (*FIGHTER_KIND_GAMEWATCH, "gamewatch"),
        (*FIGHTER_KIND_GANON, "ganon"),
        (*FIGHTER_KIND_GAOGAEN, "gaogaen"),
        (*FIGHTER_KIND_GEKKOUGA, "gekkouga"),
        (*FIGHTER_KIND_IKE, "ike"),
        (*FIGHTER_KIND_INKLING, "inkling"),
        (*FIGHTER_KIND_JACK, "jack"),
        (*FIGHTER_KIND_KAMUI, "kamui"),
        (*FIGHTER_KIND_KEN, "ken"),
        (*FIGHTER_KIND_KIRBY, "kirby"),
        (*FIGHTER_KIND_KOOPA, "koopa"),
        (*FIGHTER_KIND_KOOPAJR, "koopajr"),
        (*FIGHTER_KIND_KROOL, "krool"),
        (*FIGHTER_KIND_LINK, "link"),
        (*FIGHTER_KIND_LITTLEMAC, "littlemac"),
        (*FIGHTER_KIND_LUCARIO, "lucario"),
        (*FIGHTER_KIND_LUCAS, "lucas"),
        (*FIGHTER_KIND_LUCINA, "lucina"),
        (*FIGHTER_KIND_LUIGI, "luigi"),
        (*FIGHTER_KIND_MARIO, "mario"),
        (*FIGHTER_KIND_MARIOD, "mariod"),
        (*FIGHTER_KIND_MARTH, "marth"),
        (*FIGHTER_KIND_MASTER, "master"),
        (*FIGHTER_KIND_METAKNIGHT, "metaknight"),
        (*FIGHTER_KIND_MEWTWO, "mewtwo"),
        (*FIGHTER_KIND_MIIFIGHTER, "miifighter"),
        (*FIGHTER_KIND_MIIGUNNER, "miigunner"),
        (*FIGHTER_KIND_MIISWORDSMAN, "miiswordsman"),
        (*FIGHTER_KIND_MURABITO, "murabito"),
        (*FIGHTER_KIND_NESS, "ness"),
        (*FIGHTER_KIND_PACKUN, "packun"),
        (*FIGHTER_KIND_PACMAN, "pacman"),
        (*FIGHTER_KIND_PALUTENA, "palutena"),
        (*FIGHTER_KIND_PEACH, "peach"),
        (*FIGHTER_KIND_PFUSHIGISOU, "pfushigisou"),
        (*FIGHTER_KIND_PICHU, "pichu"),
        (*FIGHTER_KIND_PICKEL, "pickel"),
        (*FIGHTER_KIND_PIKACHU, "pikachu"),
        (*FIGHTER_KIND_PIKMIN, "pikmin"),
        (*FIGHTER_KIND_PIT, "pit"),
        (*FIGHTER_KIND_PITB, "pitb"),
        (*FIGHTER_KIND_PLIZARDON, "plizardon"),
        (*FIGHTER_KIND_POPO, "popo"),
        (*FIGHTER_KIND_NANA, "nana"),
        (*FIGHTER_KIND_PTRAINER, "ptrainer"),
        (*FIGHTER_KIND_PURIN, "purin"),
        (*FIGHTER_KIND_PZENIGAME, "pzenigame"),
        (*FIGHTER_KIND_REFLET, "reflet"),
        (*FIGHTER_KIND_RICHTER, "richter"),
        (*FIGHTER_KIND_RIDLEY, "ridley"),
        (*FIGHTER_KIND_ROBOT, "robot"),
        (*FIGHTER_KIND_ROCKMAN, "rockman"),
        (*FIGHTER_KIND_ROSETTA, "rosetta"),
        (*FIGHTER_KIND_ROY, "roy"),
        (*FIGHTER_KIND_RYU, "ryu"),
        (*FIGHTER_KIND_SAMUS, "samus"),
        (*FIGHTER_KIND_SAMUSD, "samusd"),
        (*FIGHTER_KIND_SHEIK, "sheik"),
        (*FIGHTER_KIND_SHIZUE, "shizue"),
        (*FIGHTER_KIND_SHULK, "shulk"),
        (*FIGHTER_KIND_SIMON, "simon"),
        (*FIGHTER_KIND_SNAKE, "snake"),
        (*FIGHTER_KIND_SONIC, "sonic"),
        (*FIGHTER_KIND_SZEROSUIT, "szerosuit"),
        (*FIGHTER_KIND_TANTAN, "tantan"),
        (*FIGHTER_KIND_TOONLINK, "toonlink"),
        (*FIGHTER_KIND_TRAIL, "trail"),
        (*FIGHTER_KIND_WARIO, "wario"),
        (*FIGHTER_KIND_WIIFIT, "wiifit"),
        (*FIGHTER_KIND_WOLF, "wolf"),
        (*FIGHTER_KIND_YOSHI, "yoshi"),
        (*FIGHTER_KIND_YOUNGLINK, "younglink"),
    ];
    names.iter().find(|(id, _)| *id == kind).map(|(_, name)| *name)
}

// the top of the gauge a custom moveset added for this fighter kind and costume slot
pub fn added_gauge_top_of(kind: i32, slot: usize) -> Option<f32> {
    added_gauge_top(folder_name(kind)?, slot)
}
