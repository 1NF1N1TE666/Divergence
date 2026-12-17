// claude code: what's on a player's damage card above the damage, read while the match runs, so the monado arts HUD
// (fighters/common/src/modes.rs) sits just over or under it. each frame the card's own panes are walked: whatever shows and isn't the
// card itself (its portrait, name, digits, stocks) is a gauge, the game's or a mod's, and only what's under the arts counts.
// a pane can be bigger than what's drawn in it, so for the parts a moveset's own ui/layout/info/info_melee/info_melee/layout.arc
// adds (Potemkin's tension gauge), their textures are read at boot for how far down each column starts (Outline).
// only the pieces needed are read, never the whole archive (Potemkin's is 29 MB)
use std::collections::HashMap;
use std::convert::TryInto;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use skyline::hooks::InlineCtx;

const ARC: &str = "ui/layout/info/info_melee/info_melee/layout.arc";
const PLAYER: &str = "blyt/info_melee_lct_player_00.bflyt";
const TEXTURES: &str = "timg/__Combined.bntx";
// the Part panes vanilla's info_melee_lct_player_00 has
const VANILLA_PARTS: [&str; 16] = [
    "set_parts_villager", "limit", "ko", "demon", "magic", "ink", "monad", "jack", "pickel", "trail",
    "sp_00", "sp_01", "sp_02", "sp_03", "set_parts_message_00", "brave",
];

// how far down a texture each of its columns starts, left to right (0.0 = at the top, 1.0 = nothing in it)
const COLUMNS: usize = 16;
type Outline = [f32; COLUMNS];

// (part, picture) -> its outline
static OUTLINES: Mutex<Vec<(String, String, Outline)>> = Mutex::new(Vec::new());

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
        let size = self.files.get(name)?.1;
        self.read_piece(name, 0, size)
    }

    // a piece of one file
    fn read_piece(&mut self, name: &str, from: usize, size: usize) -> Option<Vec<u8>> {
        let (at, whole) = *self.files.get(name)?;
        if from.checked_add(size)? > whole {
            return None;
        }
        let mut data = vec![0u8; size];
        self.file.seek(SeekFrom::Start(at + from as u64)).ok()?;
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

// a name that ends at its first 0 byte
fn name_of(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

// a part layout's pictures that show a whole texture: (pane, texture)
fn pictures(flyt: &[u8]) -> Vec<(String, String)> {
    let sections = sections(flyt);
    let section = |kind: &[u8]| sections.iter().find(|section| &section[..4] == kind).copied();
    let (Some(textures), Some(materials)) = (section(b"txl1"), section(b"mat1")) else { return Vec::new() };
    let picture = |pane: &[u8]| -> Option<(String, String)> {
        // corners of the texture it shows: top left first, bottom right last
        if *pane.get(0x66)? == 0 || f32_at(pane, 0x68)? != 0.0 || f32_at(pane, 0x6C)? != 0.0
        || f32_at(pane, 0x80)? != 1.0 || f32_at(pane, 0x84)? != 1.0 {
            return None;
        }
        let material = u16_at(pane, 0x64)? as usize;
        if material >= u16_at(materials, 8)? as usize {
            return None;
        }
        let material = u32_at(materials, 12 + material * 4)? as usize;
        // how many textures the material has, and its first
        if u32_at(materials, material + 0x1C)? & 3 == 0 {
            return None;
        }
        let texture = u16_at(materials, material + 0x2C)? as usize;
        if texture >= u16_at(textures, 8)? as usize {
            return None;
        }
        let name = 12 + u32_at(textures, 12 + texture * 4)? as usize;
        Some((name_of(pane.get(12..36)?), name_of(textures.get(name..)?)))
    };
    sections.iter().filter(|section| &section[..4] == b"pic1").filter_map(|pane| picture(pane)).collect()
}

// claude code: true if a compressed 4x4 block draws anything to speak of. `alpha` is the channel the texture's alpha comes from
// (2 red, 3 green, 5 alpha). goes by the highest alpha the block can have. a block it can't tell about counts as drawn
fn is_block_drawn(format: u32, alpha: u8, block: &[u8]) -> bool {
    const LEAST: u32 = 48;
    let pair = |at: usize| block[at].max(block[at + 1]) as u32 >= LEAST;
    match format {
        // BC1: one bit of alpha, only with the first colour not above the second
        0x1A => u16_at(block, 0) > u16_at(block, 2) || u32_at(block, 4) != Some(u32::MAX),
        // BC2
        0x1B => block[..8].iter().any(|byte| *byte & 0xF >= 3 || *byte >> 4 >= 3),
        // BC3
        0x1C => pair(0),
        // BC4, BC5
        0x1D if alpha == 2 => pair(0),
        0x1E if alpha == 2 => pair(0),
        0x1E if alpha == 3 => pair(8),
        // BC7: the mode is the lowest bit set, and only 4 to 7 have alpha
        0x20 if alpha == 5 => {
            let bits = u128::from_le_bytes(block.try_into().unwrap());
            let ends = |from: u32, size: u32, count: u32| {
                (0..count).any(|end| ((bits >> (from + end * size)) as u32 & ((1 << size) - 1)) << (8 - size) >= LEAST)
            };
            match block[0].trailing_zeros() {
                // these can swap alpha with a colour
                4 => bits >> 5 & 3 != 0 || ends(38, 6, 2),
                5 => bits >> 6 & 3 != 0 || ends(50, 8, 2),
                6 => ends(49, 7, 2),
                7 => ends(74, 5, 4),
                8 => false,
                _ => true,
            }
        }
        _ => true,
    }
}

// a block-compressed texture's outline. `height` is how many 8-row pieces (GOBs) tall its tiles are
fn outline(format: u32, alpha: u8, (width, rows): (usize, usize), height: usize, data: &[u8]) -> Option<Outline> {
    let size = if format == 0x1A || format == 0x1D { 8 } else { 16 };
    if !(0x1A..=0x20).contains(&format) || format == 0x1F || width == 0 || rows == 0 {
        return None;
    }
    let across = (width * size + 63) / 64;
    let mut outline = [1.0f32; COLUMNS];
    for y in 0..rows {
        for x in 0..width {
            let byte = x * size;
            let at = y / (8 * height) * across * 512 * height + byte / 64 * 512 * height + y % (8 * height) / 8 * 512
                + byte % 64 / 32 * 256 + y % 8 / 2 * 64 + byte % 32 / 16 * 32 + y % 2 * 16 + byte % 16;
            if is_block_drawn(format, alpha, data.get(at..at + size)?) {
                let first = x * COLUMNS / width;
                let last = ((x + 1) * COLUMNS - 1) / width;
                for column in first..=last.min(COLUMNS - 1) {
                    outline[column] = outline[column].min(y as f32 / rows as f32);
                }
            }
        }
    }
    Some(outline)
}

// every texture in the archive: name -> where its information is in the header
fn texture_list(header: &[u8]) -> Option<HashMap<String, usize>> {
    if header.get(..4)? != b"BNTX" {
        return None;
    }
    let (count, list) = (u32_at(header, 0x24)? as usize, u32_at(header, 0x28)? as usize);
    let mut textures = HashMap::new();
    for index in 0..count {
        let info = u32_at(header, list + index * 8)? as usize;
        let name = u32_at(header, info + 0x60)? as usize;
        textures.insert(name_of(header.get(name + 2..name + 2 + u16_at(header, name)? as usize)?), info);
    }
    Some(textures)
}

// the outlines of the parts this archive adds to the card
fn added_outlines(path: &Path) -> Option<Vec<(String, String, Outline)>> {
    let mut sarc = Sarc::open(path)?;
    let player = sarc.read(PLAYER)?;
    let parts: Vec<String> = sections(&player).iter()
        .filter(|section| &section[..4] == b"prt1")
        .filter_map(|section| section.get(12..36).map(name_of))
        .filter(|name| !VANILLA_PARTS.contains(&name.as_str()))
        .collect();
    if parts.is_empty() {
        return None;
    }
    // everything before the pictures themselves
    let start = sarc.read_piece(TEXTURES, 0, 0x38)?;
    let header = sarc.read_piece(TEXTURES, 0, u32_at(&start, 0x30)? as usize)?;
    let textures = texture_list(&header)?;
    let mut outlines = Vec::new();
    for part in parts {
        let plain = format!("info_melee_lct_{}.bflyt", part);
        let first = format!("info_melee_lct_{}_00.bflyt", part);
        let Some(source) = sarc.files.keys()
            .find(|name| name.starts_with("blyt/") && (name.ends_with(&plain) || name.ends_with(&first)))
            .cloned() else { continue };
        let Some(flyt) = sarc.read(&source) else { continue };
        for (pane, texture) in pictures(&flyt) {
            let Some(info) = textures.get(&texture).copied() else { continue };
            let mut read = || -> Option<Outline> {
                let format = u32_at(&header, info + 0x1C)? >> 8;
                let blocks = |at: usize| u32_at(&header, info + at).map(|size| (size as usize + 3) / 4);
                let pointers = u32_at(&header, info + 0x70)? as usize;
                let data = sarc.read_piece(TEXTURES, u32_at(&header, pointers)? as usize, u32_at(&header, info + 0x50)? as usize)?;
                outline(format, *header.get(info + 0x5B)?, (blocks(0x24)?, blocks(0x28)?), 1 << (u32_at(&header, info + 0x34)? & 7), &data)
            };
            if let Some(outline) = read() {
                outlines.push((part.clone(), pane, outline));
            }
        }
    }
    Some(outlines)
}

// the moveset scan (config::scan_movesets) found a moveset in this mod folder
pub fn scan(folder: &Path) {
    let path = folder.join(ARC);
    if !path.exists() {
        return;
    }
    let Some(found) = added_outlines(&path) else { return };
    crate::log(&format!("[Divergence] {}: {} gauge pictures read", path.display(), found.len()));
    if let Ok(mut outlines) = OUTLINES.lock() {
        for outline in found {
            if !outlines.iter().any(|old| old.0 == outline.0 && old.1 == outline.1) {
                outlines.push(outline);
            }
        }
    }
}

// the cards on screen, by place (p1 to p8), 0 = none. each is its nn::ui2d::Pane
const NO_CARD: AtomicUsize = AtomicUsize::new(0);
static CARDS: [AtomicUsize; 8] = [NO_CARD; 8];

// forgets the cards. they're gone once the match's HUD is
pub fn forget_cards() {
    for card in CARDS.iter() {
        card.store(0, Ordering::Relaxed);
    }
}

// hdr: the battle HUD setting a card up (utils/src/ui.rs, get_set_info_alpha). x0 is the card's layout
#[skyline::hook(offset = 0x1b6cc08, inline)]
unsafe fn card_setup_hook(ctx: &mut InlineCtx) {
    let view = *(ctx.registers[0].x() as *const usize).add(1);
    if view == 0 {
        return;
    }
    let layout = *(view as *const usize).add(3);
    if layout == 0 {
        return;
    }
    let card = *(layout as *const usize);
    if card == 0 {
        return;
    }
    let name = Pane(card).name();
    if let Some(place) = name.strip_prefix('p').and_then(|place| place.parse::<usize>().ok()) {
        if (1..=CARDS.len()).contains(&place) {
            CARDS[place - 1].store(card, Ordering::Relaxed);
        }
    }
}

// hdr: the match's HUD going away (utils/src/ui.rs, melee_ui_teardown)
#[skyline::hook(offset = 0x134cb38, inline)]
unsafe fn card_teardown_hook(_ctx: &mut InlineCtx) {
    forget_cards();
}

// installs the card hooks
pub fn install() {
    skyline::install_hooks!(card_setup_hook, card_teardown_hook);
}

// a pane of the running HUD (nn::ui2d::Pane)
#[derive(Clone, Copy)]
struct Pane(usize);

impl Pane {
    unsafe fn read<T: Copy>(self, at: usize) -> T {
        *((self.0 + at) as *const T)
    }

    // what kind of pane it is: each has its own vtable
    unsafe fn kind(self) -> usize { self.read(0) }
    unsafe fn size(self) -> (f32, f32) { (self.read(0x50), self.read(0x54)) }
    unsafe fn is_visible(self) -> bool { self.read::<u8>(0x58) & 1 != 0 }
    // its alpha carries over to the panes under it
    unsafe fn shares_alpha(self) -> bool { self.read::<u8>(0x58) & 2 != 0 }
    unsafe fn alpha(self) -> u8 { self.read(0x5A) }
    // which side or corner of it its position is
    unsafe fn origin(self) -> u8 { self.read(0x5B) }
    // where it is on screen: (x, y) and its scale
    unsafe fn place(self) -> ((f32, f32), (f32, f32)) {
        let matrix: [f32; 12] = self.read(0x70);
        ((matrix[3], matrix[7]), (matrix[0], matrix[5]))
    }
    unsafe fn name(self) -> String { name_of(&self.read::<[u8; 24]>(0xB0)) }

    // the panes under it: a ring of links, each 8 bytes into its pane
    unsafe fn children(self) -> Vec<Pane> {
        let ring = self.0 + 0x20;
        let mut children = Vec::new();
        let mut link: usize = self.read(0x28);
        while link != ring && link != 0 {
            children.push(Pane(link - 8));
            link = *((link + 8) as *const usize);
        }
        children
    }

    // the first pane with this name, itself or under it
    unsafe fn find(self, name: &str) -> Option<Pane> {
        let bytes: [u8; 24] = self.read(0xB0);
        if bytes.starts_with(name.as_bytes()) && bytes.get(name.len()).map_or(true, |byte| *byte == 0) {
            return Some(self);
        }
        for child in self.children() {
            if let Some(found) = child.find(name) {
                return Some(found);
            }
        }
        None
    }
}

// the card's own panes, by how their names start. the rest of what's on a card is a gauge
const CARD_PANES: [&str; 19] = [
    "set_rep_", "name_bg", "charge", "set_txt_00", "face_bg", "spirits", "dig_", "shtdwn_", "stock", "coin", "dragoon",
    "fp_bg", "set_txt_lv_", "set_txt_score_", "set_parts_message_", "reach", "set_shtdwn_", "star_", "set_stock_",
];

// the arts HUD at its own place, in card units from the card's middle: left, right, bottom and top edge of what it draws.
// its icon, then its time bar (build.py in the divergence skill's studies/monado-hud)
const ARTS_BOXES: [(f32, f32, f32, f32); 2] = [(-214.0, -134.0, 3.0, 95.0), (-220.0, -86.0, 28.0, 52.0)];
const ARTS_GAP: f32 = 2.0;
// how far from its own place it can go, down and up. anim raise's frame 0 is the lowest (build.py RAISE_LOWEST)
pub const ARTS_LOWEST: f32 = -40.0;
pub const ARTS_HIGHEST: f32 = 260.0;

// what a walk through a card needs to know
struct Card<'a> {
    place: (f32, f32),
    scale: (f32, f32),
    // the kinds of pane that draw nothing themselves, and text, whose box is far bigger than its letters
    undrawn: [usize; 3],
    outlines: &'a [(String, String, Outline)],
}

impl Card<'_> {
    // adds the heights (from, to) where the arts would cover this pane or the ones under it. `part` is the moveset's own
    // part it's in
    unsafe fn cover(&self, pane: Pane, part: Option<&str>, is_own: bool, covered: &mut Vec<(f32, f32)>) {
        if !pane.is_visible() || (pane.alpha() == 0 && pane.shares_alpha()) {
            return;
        }
        let name = pane.name();
        if !is_own && CARD_PANES.iter().any(|own| name.starts_with(own)) {
            return;
        }
        let part = self.outlines.iter().map(|outline| outline.0.as_str()).find(|part| *part == name).or(part);
        // past a part, a name like the card's is the part's own
        let is_own = is_own || pane.kind() == self.undrawn[0];
        self.cover_pane(pane, part, &name, covered);
        for child in pane.children() {
            self.cover(child, part, is_own, covered);
        }
    }

    // the same for one pane alone
    unsafe fn cover_pane(&self, pane: Pane, part: Option<&str>, name: &str, covered: &mut Vec<(f32, f32)>) {
        const LEAST_ALPHA: u8 = 48;
        if self.undrawn.contains(&pane.kind()) || pane.alpha() < LEAST_ALPHA {
            return;
        }
        let (place, scale) = pane.place();
        let (width, height) = pane.size();
        let width = width * scale.0 / self.scale.0;
        let height = (height * scale.1 / self.scale.1).abs();
        // a negative width is a flipped picture
        let (is_flipped, width) = (width < 0.0, width.abs());
        if !(width * height > 0.0) {
            return;
        }
        let origin = pane.origin();
        let left = (place.0 - self.place.0) / self.scale.0 - match origin & 3 { 1 => 0.0, 2 => width, _ => width / 2.0 };
        let top = (place.1 - self.place.1) / self.scale.1 + match origin >> 2 & 3 { 1 => 0.0, 2 => height, _ => height / 2.0 };
        let outline = self.outlines.iter()
            .find(|outline| Some(outline.0.as_str()) == part && outline.1 == name)
            .map_or([0.0; COLUMNS], |outline| outline.2);
        let step = width / COLUMNS as f32;
        for column in 0..COLUMNS {
            let down = outline[if is_flipped { COLUMNS - 1 - column } else { column }];
            if down >= 1.0 {
                continue;
            }
            let from = left + step * column as f32;
            for (arts_left, arts_right, arts_bottom, arts_top) in ARTS_BOXES {
                if from < arts_right && from + step > arts_left {
                    covered.push((top - height - arts_top, top - height * down - arts_bottom));
                }
            }
        }
    }
}

// the place of an entry's card, read the way Dionysus does (src/hud_grafts.rs, entry_hud). None while it has none
unsafe fn card_of(manager: usize, entry: usize) -> Option<Pane> {
    if manager == 0 || entry >= 8 {
        return None;
    }
    let entries = *(manager as *const usize);
    if entries == 0 {
        return None;
    }
    let information = *((entries + 0x20 + entry * 8) as *const usize);
    if information == 0 || *((information + 0x41E8) as *const u8) == 0 {
        return None;
    }
    let card = CARDS.get(*((information + 0x41E4) as *const u32) as usize)?.load(Ordering::Relaxed);
    if card == 0 { None } else { Some(Pane(card)) }
}

// the height nearest the arts HUD's own place (0.0) where it covers none of the gauges on this entry's card right now, and
// true if `now`, the height it's at, does as well. None while the card isn't on screen. `manager` is the FighterManager
pub unsafe fn arts_height(manager: usize, entry: usize, now: f32) -> Option<(f32, bool)> {
    let card = card_of(manager, entry)?;
    let (place, scale) = card.place();
    if !card.is_visible() || card.alpha() == 0 || !(scale.0 > 0.01 && scale.1 > 0.01) {
        return None;
    }
    let undrawn = [card.kind(), card.find("set_info_alpha")?.kind(), card.find("set_txt_00")?.kind()];
    let mut covered = Vec::new();
    {
        let outlines = OUTLINES.lock().ok()?;
        let walk = Card { place, scale, undrawn, outlines: &outlines };
        for child in card.children() {
            walk.cover(child, None, false, &mut covered);
        }
    }
    let is_free = |height: f32, gap: f32| !covered.iter().any(|(from, to)| height > from - gap && height < to + gap);
    // it's either at its own place, or just under or over something
    let best = covered.iter()
        .flat_map(|(from, to)| vec![from - ARTS_GAP, to + ARTS_GAP])
        .chain(std::iter::once(0.0))
        .filter(|height| (ARTS_LOWEST..=ARTS_HIGHEST).contains(height) && is_free(*height, ARTS_GAP - 0.01))
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap_or(0.0);
    Some((best, is_free(now, 0.0)))
}
