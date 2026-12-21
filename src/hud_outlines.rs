// claude code: how far down a texture starts, for the gauges a moveset adds to the damage card (hud_gauges.rs): a pane can
// be bigger than what's drawn in it. for the parts a moveset's own ui/layout/info/info_melee/info_melee/layout.arc adds
// (Potemkin's tension gauge), their textures are read once at boot. only the pieces needed are read, never the whole
// archive (Potemkin's is 29 MB): SARC archive -> BFLYT layout -> BNTX textures -> their compressed blocks
use std::collections::HashMap;
use std::convert::TryInto;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

const ARC: &str = "ui/layout/info/info_melee/info_melee/layout.arc";
const PLAYER: &str = "blyt/info_melee_lct_player_00.bflyt";
const TEXTURES: &str = "timg/__Combined.bntx";
// the Part panes vanilla's info_melee_lct_player_00 has
const VANILLA_PARTS: [&str; 16] = [
    "set_parts_villager", "limit", "ko", "demon", "magic", "ink", "monad", "jack", "pickel", "trail",
    "sp_00", "sp_01", "sp_02", "sp_03", "set_parts_message_00", "brave",
];

// how far down a texture each of its columns starts, left to right (0.0 = at the top, 1.0 = nothing in it)
pub const COLUMNS: usize = 16;
pub type Outline = [f32; COLUMNS];

// (part, picture) -> its outline
pub static OUTLINES: Mutex<Vec<(String, String, Outline)>> = Mutex::new(Vec::new());

// BNTX block compression formats
const BC1: u32 = 0x1A;
const BC2: u32 = 0x1B;
const BC3: u32 = 0x1C;
const BC4: u32 = 0x1D;
const BC5: u32 = 0x1E;
const BC7: u32 = 0x20;

// where a texture's fields sit in its BNTX information (BRTI)
const BRTI_FORMAT: usize = 0x1C;
const BRTI_WIDTH: usize = 0x24;
const BRTI_HEIGHT: usize = 0x28;
const BRTI_BLOCK_HEIGHT: usize = 0x34;
const BRTI_DATA_SIZE: usize = 0x50;
const BRTI_ALPHA_CHANNEL: usize = 0x5B;
const BRTI_NAME: usize = 0x60;
const BRTI_DATA_POINTERS: usize = 0x70;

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
        // one bit of alpha, only with the first colour not above the second
        BC1 => u16_at(block, 0) > u16_at(block, 2) || u32_at(block, 4) != Some(u32::MAX),
        BC2 => block[..8].iter().any(|byte| *byte & 0xF >= 3 || *byte >> 4 >= 3),
        BC3 => pair(0),
        BC4 if alpha == 2 => pair(0),
        BC5 if alpha == 2 => pair(0),
        BC5 if alpha == 3 => pair(8),
        // the mode is the lowest bit set, and only 4 to 7 have alpha
        BC7 if alpha == 5 => {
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
    let size = if format == BC1 || format == BC4 { 8 } else { 16 };
    if ![BC1, BC2, BC3, BC4, BC5, BC7].contains(&format) || width == 0 || rows == 0 {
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
        let name = u32_at(header, info + BRTI_NAME)? as usize;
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
                let format = u32_at(&header, info + BRTI_FORMAT)? >> 8;
                let blocks = |at: usize| u32_at(&header, info + at).map(|size| (size as usize + 3) / 4);
                let pointers = u32_at(&header, info + BRTI_DATA_POINTERS)? as usize;
                let data = sarc.read_piece(TEXTURES, u32_at(&header, pointers)? as usize, u32_at(&header, info + BRTI_DATA_SIZE)? as usize)?;
                outline(format, *header.get(info + BRTI_ALPHA_CHANNEL)?, (blocks(BRTI_WIDTH)?, blocks(BRTI_HEIGHT)?), 1 << (u32_at(&header, info + BRTI_BLOCK_HEIGHT)? & 7), &data)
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
