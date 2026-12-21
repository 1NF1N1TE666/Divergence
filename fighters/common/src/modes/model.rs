use super::*;
use std::convert::TryInto;

// the body parts a fighter has, for effects that go on them (the aura, the art glows), worked out once from the model
// (body_model). every skeleton has a hip
pub const BODY_SWORD: i32 = 1;
pub const BODY_HANDS: i32 = 2;
pub const BODY_FEET: i32 = 4;
pub const BODY_WAIST: i32 = 8;
const BODY_HIP: i32 = 16;
// an effect whose part is missing goes on the next one the fighter has
const BODY_CHAIN: [i32; 5] = [BODY_SWORD, BODY_HANDS, BODY_FEET, BODY_WAIST, BODY_HIP];

// how many costumes the game has for each fighter. the ones past them only exist in mods
const GAME_COSTUMES: i32 = 8;

// a file in a costume's folder, or the same file from another costume of that mod: movesets keep one copy and share it
// across their slots (config.json's share-to-added)
fn shared_file(costume: &std::path::Path, file: &str) -> Option<std::path::PathBuf> {
    let own = costume.join(file);
    if own.exists() {
        return Some(own);
    }
    config::entries(costume.parent()?).map(|other| other.path().join(file)).find(|path| path.exists())
}

// the model a mod has for a costume. one of the game's own costumes only counts with a model of its own
fn costume_model(body: &std::path::Path, color: i32) -> Option<std::path::PathBuf> {
    let costume = body.join(format!("c{:02}", color));
    if !costume.exists() || (color < GAME_COSTUMES && !costume.join("model.numshb").exists()) {
        return None;
    }
    shared_file(&costume, "model.numshb")
}

// the model a mod folder has for this fighter's costume, found by the fighter's own name
unsafe fn modded_model(boma: &mut BattleObjectModuleAccessor) -> Option<std::path::PathBuf> {
    let agent = boma.object().agent_kind_hash.hash;
    let color = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    config::entries("sd:/ultimate/mods")
        .filter(|folder| !folder.file_name().to_string_lossy().starts_with('.'))
        .flat_map(|folder| config::entries(folder.path().join("fighter")))
        .filter(|fighter| hash40(&format!("fighter_kind_{}", fighter.file_name().to_string_lossy())) == agent)
        .find_map(|fighter| costume_model(&fighter.path().join("model/body"), color))
}

// claude code: one of the game's own files, read through ARCropolis (its arcrop_load_file, looked up by name so the plugin
// still loads without it). None if it can't be read or there's no memory for it
unsafe fn game_file(path: &str) -> Option<Vec<u8>> {
    type FileSize = extern "C" fn(u64, &mut usize) -> bool;
    type LoadFile = extern "C" fn(u64, *mut u8, usize, &mut usize) -> bool;
    let mut size_address: usize = 0;
    let mut load_address: usize = 0;
    skyline::nn::ro::LookupSymbol(&mut size_address, "arcrop_get_decompressed_size\0".as_ptr() as _);
    skyline::nn::ro::LookupSymbol(&mut load_address, "arcrop_load_file\0".as_ptr() as _);
    if size_address == 0 || load_address == 0 {
        return None;
    }
    let file_size: FileSize = std::mem::transmute(size_address);
    let load_file: LoadFile = std::mem::transmute(load_address);
    let mut size = 0;
    if !file_size(hash40(path), &mut size) || size == 0 {
        return None;
    }
    let mut data: Vec<u8> = Vec::new();
    data.try_reserve_exact(size).ok()?;
    data.resize(size, 0);
    let mut read = 0;
    if !load_file(hash40(path), data.as_mut_ptr(), size, &mut read) {
        return None;
    }
    Some(data)
}

// the game's table of fighter names by kind (smashline reads the same one)
const FIGHTER_NAMES: usize = 0x4f81e20;
const FIGHTER_NAME_COUNT: i32 = 118;

// a fighter's name in the game's files
unsafe fn fighter_name(kind: i32) -> Option<&'static str> {
    if !(0..FIGHTER_NAME_COUNT).contains(&kind) {
        return None;
    }
    let names = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize + FIGHTER_NAMES;
    std::ffi::CStr::from_ptr(*(names as *const *const u8).add(kind as usize) as _).to_str().ok()
}

// the model and skeleton this fighter's costume uses: a mod's, or else the game's own. added skins often leave the
// skeleton out
unsafe fn open_model(boma: &mut BattleObjectModuleAccessor) -> Option<(SsbhFile, Vec<u8>)> {
    let name = fighter_name(boma.kind());
    let color = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    let from_game = |file: &str| game_file(&format!("fighter/{}/model/body/c{:02}/{}", name?, color, file));
    if let Some(model) = modded_model(boma) {
        let skeleton = model.parent()
            .and_then(|costume| shared_file(costume, "model.nusktb"))
            .and_then(|path| std::fs::read(path).ok())
            .filter(|skeleton| !skeleton.is_empty())
            .or_else(|| from_game("model.nusktb"))
            .unwrap_or_default();
        return Some((SsbhFile::new(std::fs::File::open(model).ok()?), skeleton));
    }
    Some((SsbhFile::new(std::io::Cursor::new(from_game("model.numshb")?)), from_game("model.nusktb")?))
}

trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

// claude code: reads model files (SSBH) in pieces of 64 KB, so a modded 15 MB model is never whole in memory.
// pointers in them count from where they're written, and an array is a pointer and a count
struct SsbhFile {
    file: Box<dyn ReadSeek>,
    pieces: std::collections::HashMap<u64, Vec<u8>>
}

impl SsbhFile {
    const PIECE: u64 = 0x10000;
    const MAX_PIECES: usize = 32;

    fn new(file: impl ReadSeek + 'static) -> Self {
        Self { file: Box::new(file), pieces: Default::default() }
    }

    // N bytes from a place in the file. a piece runs 8 bytes into the next, so no value is ever split between two
    fn bytes<const N: usize>(&mut self, offset: u64) -> Option<[u8; N]> {
        use std::io::{Read, Seek, SeekFrom};
        let piece = offset / Self::PIECE;
        if !self.pieces.contains_key(&piece) {
            if self.pieces.len() >= Self::MAX_PIECES {
                self.pieces.clear();
            }
            let mut data = Vec::new();
            self.file.seek(SeekFrom::Start(piece * Self::PIECE)).ok()?;
            (&mut self.file).take(Self::PIECE + 8).read_to_end(&mut data).ok()?;
            self.pieces.insert(piece, data);
        }
        let start = (offset % Self::PIECE) as usize;
        self.pieces[&piece].get(start..start + N)?.try_into().ok()
    }

    fn u16(&mut self, offset: u64) -> Option<u16> { self.bytes(offset).map(u16::from_le_bytes) }
    fn u32(&mut self, offset: u64) -> Option<u32> { self.bytes(offset).map(u32::from_le_bytes) }
    fn u64(&mut self, offset: u64) -> Option<u64> { self.bytes(offset).map(u64::from_le_bytes) }
    fn f32(&mut self, offset: u64) -> Option<f32> { self.bytes(offset).map(f32::from_le_bytes) }

    fn pointer(&mut self, offset: u64) -> Option<u64> {
        self.u64(offset)?.checked_add(offset)
    }

    fn array(&mut self, offset: u64) -> Option<(u64, u64)> {
        Some((self.pointer(offset)?, self.u64(offset + 8)?))
    }

    // a name, lower case
    fn name(&mut self, offset: u64) -> Option<String> {
        let mut at = self.pointer(offset)?;
        let mut name = String::new();
        if at == offset {
            return Some(name);
        }
        loop {
            let [byte] = self.bytes::<1>(at)?;
            if byte == 0 || name.len() > 64 {
                return Some(name);
            }
            name.push(byte.to_ascii_lowercase() as char);
            at += 1;
        }
    }
}

// a skeleton file: each bone's name, the bone it hangs from (-1 = none), and its matrix (from the bone's space to the
// model's) and the inverse of that
#[derive(Default)]
struct Skeleton {
    names: Vec<String>,
    parents: Vec<i16>,
    matrices: Vec<[f32; 16]>,
    inverses: Vec<[f32; 16]>
}

impl Skeleton {
    fn read(data: Vec<u8>) -> Option<Self> {
        let mut file = SsbhFile::new(std::io::Cursor::new(data));
        let (entries, count) = file.array(0x18)?;
        let (matrices, inverses) = (file.pointer(0x28)?, file.pointer(0x38)?);
        let mut skeleton = Self::default();
        for i in 0..count.min(0x1000) {
            skeleton.names.push(file.name(entries + i * 0x10)?);
            skeleton.parents.push(file.u16(entries + i * 0x10 + 0xA)? as i16);
            let mut matrix = [0.0; 16];
            let mut inverse = [0.0; 16];
            for j in 0..16 {
                matrix[j] = file.f32(matrices + i * 0x40 + j as u64 * 4)?;
                inverse[j] = file.f32(inverses + i * 0x40 + j as u64 * 4)?;
            }
            skeleton.matrices.push(matrix);
            skeleton.inverses.push(inverse);
        }
        Some(skeleton)
    }

    fn has(&self, bone: &str) -> bool {
        self.index(bone).is_some()
    }

    fn index(&self, bone: &str) -> Option<usize> {
        self.names.iter().position(|name| name == bone)
    }

    // a bone and every bone under it
    fn tree(&self, bone: &str) -> Vec<String> {
        let Some(root) = self.index(bone) else { return Vec::new() };
        let is_under = |index: usize| {
            let mut at = index;
            for _ in 0..self.names.len() {
                if at == root {
                    return true;
                }
                match self.parents.get(at) {
                    Some(parent) if *parent >= 0 => at = *parent as usize,
                    _ => return false
                }
            }
            false
        };
        (0..self.names.len()).filter(|index| is_under(*index)).map(|index| self.names[index].clone()).collect()
    }
}

// one piece of a model: where its vertices are, the bone it's on as a whole (empty if none), and the bones its
// vertices follow (name, where the weights are, how many)
struct Mesh {
    parent: String,
    positions: u64,
    stride: u64,
    vertex_count: u64,
    bones: Vec<(String, u64, u64)>
}

// every piece of a model. numshb version 1.10, the one the game's and the modding tools' models use
fn read_meshes(file: &mut SsbhFile) -> Option<Vec<Mesh>> {
    if (file.u16(0x14)?, file.u16(0x16)?) != (1, 10) {
        return None;
    }
    let (objects, object_count) = file.array(0x88)?;
    let (buffers, _) = file.array(0xB0)?;
    let (riggings, rigging_count) = file.array(0xD0)?;
    // the first vertex buffer holds the positions
    let positions = file.pointer(buffers)?;
    let mut rigs = Vec::new();
    for i in 0..rigging_count.min(0x1000) {
        let rigging = riggings + i * 0x28;
        let key = (file.name(rigging)?, file.u64(rigging + 8)?);
        let (bones, bone_count) = file.array(rigging + 0x18)?;
        let mut followed = Vec::new();
        for j in 0..bone_count.min(0x1000) {
            let bone = bones + j * 0x18;
            let (weights, size) = file.array(bone + 8)?;
            followed.push((file.name(bone)?, weights, size / 6));
        }
        rigs.push((key, followed));
    }
    let mut meshes = Vec::new();
    for i in 0..object_count.min(0x1000) {
        let object = objects + i * 0xD0;
        let key = (file.name(object)?, file.u64(object + 8)?);
        meshes.push(Mesh {
            parent: file.name(object + 0x10)?,
            positions: positions + file.u32(object + 0x24)? as u64,
            stride: file.u32(object + 0x34)? as u64,
            vertex_count: file.u32(object + 0x18)? as u64,
            bones: rigs.iter().filter(|(rig, _)| *rig == key).flat_map(|(_, followed)| followed.iter().cloned()).collect()
        });
    }
    Some(meshes)
}

// a point through a matrix of a skeleton file
fn through(point: [f32; 3], matrix: &[f32; 16]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = point[0] * matrix[i] + point[1] * matrix[4 + i] + point[2] * matrix[8 + i] + matrix[12 + i];
    }
    out
}

// claude code: the middle of a weapon, from its bone: halfway to the farthest the vertices on that bone (or one under it) reach,
// along the way they reach the most. None if nothing in the model follows it
fn weapon_middle(file: &mut SsbhFile, meshes: &[Mesh], skeleton: &Skeleton, bone: &str) -> Option<[f32; 3]> {
    let inverse = skeleton.inverses[skeleton.index(bone)?];
    let tree = skeleton.tree(bone);
    let mut reach = [0.0f32; 3];
    for mesh in meshes {
        let mut vertices: Vec<u64> = Vec::new();
        // a mesh on one bone as a whole is in that bone's space, any other in the model's
        let parent = if tree.contains(&mesh.parent) { skeleton.index(&mesh.parent) } else { None };
        if parent.is_some() {
            vertices.extend(0..mesh.vertex_count);
        }
        // the vertices that mostly follow the bone
        for (_, weights, count) in mesh.bones.iter().filter(|followed| tree.contains(&followed.0)) {
            for i in 0..*count {
                let at = *weights + i * 6;
                if file.f32(at + 2)? >= 0.5 {
                    vertices.push(file.u16(at)? as u64);
                }
            }
        }
        for vertex in vertices {
            let at = mesh.positions + vertex * mesh.stride;
            let mut pos = [file.f32(at)?, file.f32(at + 4)?, file.f32(at + 8)?];
            if let Some(parent) = parent {
                pos = through(pos, &skeleton.matrices[parent]);
            }
            for (axis, value) in through(pos, &inverse).iter().copied().enumerate() {
                if value.abs() > reach[axis].abs() {
                    reach[axis] = value;
                }
            }
        }
    }
    let longest = (0..3).fold(0, |best, axis| if reach[axis].abs() > reach[best].abs() { axis } else { best });
    if reach[longest] == 0.0 {
        return None;
    }
    let mut middle = [0.0; 3];
    middle[longest] = reach[longest] / 2.0;
    Some(middle)
}

// what a model says about its fighter: its body parts (BODY_*), the bones its weapons are on, those and every bone under
// them, and the blade effects go on (its bone, and its middle from there)
#[derive(Default)]
pub struct BodyModel {
    bones: i32,
    pub weapons: Vec<u64>,
    pub weapon_tree: Vec<u64>,
    blade: Option<(u64, [f32; 3])>
}

// claude code: a weapon is whatever the model has on a bone named like one, or on the bones that hold things (haver, havel).
// the same search for the game's fighters and custom movesets: on the game's own models it finds each sword, plus hammers,
// bats, staffs and the like. a sheath or a sword on the back doesn't count
const WEAPON_WORDS: [&str; 11] = ["sword", "katana", "saber", "knife", "blade", "hammer", "stick", "spear", "axe", "staff", "wand"];
const NOT_WEAPON_WORDS: [&str; 5] = ["back", "strap", "holder", "sheath", "case"];

// true for a bone named like a weapon
fn is_weapon_name(name: &str) -> bool {
    WEAPON_WORDS.iter().any(|word| name.contains(word)) && !NOT_WEAPON_WORDS.iter().any(|word| name.contains(word))
}

// reads a model and its skeleton. an empty skeleton still gives the hands and feet, and the waist everyone but R.O.B. has
fn read_body(file: &mut SsbhFile, skeleton: Vec<u8>) -> Option<BodyModel> {
    let meshes = read_meshes(file)?;
    let skeleton = Skeleton::read(skeleton).unwrap_or_default();
    // a model with no hands never names a hand
    let mut bones = BODY_HIP;
    for mesh in meshes.iter() {
        for name in mesh.bones.iter().map(|followed| followed.0.as_str()).chain(std::iter::once(mesh.parent.as_str())) {
            if name == "handl" || name == "handr" || name.contains("finger") || name.contains("wrist") {
                bones |= BODY_HANDS;
            } else if name == "footl" || name == "footr" || name.contains("ankle") {
                bones |= BODY_FEET;
            }
        }
    }
    if skeleton.names.is_empty() {
        return Some(BodyModel { bones: bones | BODY_WAIST, ..Default::default() });
    }
    // a hand or foot under another name can't be followed. R.O.B.'s skeleton has no waist, and its hands are havel and haver
    let hands = if skeleton.has("waist") { ["handl", "handr"] } else { ["havel", "haver"] };
    if !hands.iter().all(|bone| skeleton.has(bone)) {
        bones &= !BODY_HANDS;
    }
    if !(skeleton.has("footl") && skeleton.has("footr")) {
        bones &= !BODY_FEET;
    }
    if skeleton.has("waist") {
        bones |= BODY_WAIST;
    }

    let named = skeleton.names.iter().map(|name| name.as_str()).filter(|name| is_weapon_name(name));
    let mut found: Vec<(&str, [f32; 3])> = Vec::new();
    let mut weapon_tree: Vec<String> = Vec::new();
    for bone in named.chain(["haver", "havel"].iter().copied()) {
        // a weapon inside another is the same one, and would grow twice
        let tree = skeleton.tree(bone);
        if weapon_tree.iter().any(|known| known == bone) || found.iter().any(|(weapon, _)| tree.iter().any(|name| name == weapon)) {
            continue;
        }
        if let Some(middle) = weapon_middle(file, &meshes, &skeleton, bone) {
            found.push((bone, middle));
            weapon_tree.extend(tree);
        }
    }
    // effects go on the longest, the first one if they're alike
    let mut blade = None;
    let mut longest = 0.0;
    for (bone, middle) in found.iter() {
        let length = middle.iter().fold(0.0f32, |most, value| most.max(value.abs()));
        if length > longest + 0.1 {
            longest = length;
            blade = Some((hash40(bone), *middle));
        }
    }
    if blade.is_some() {
        bones |= BODY_SWORD;
    }
    Some(BodyModel {
        bones,
        weapons: found.iter().map(|(bone, _)| hash40(bone)).collect(),
        weapon_tree: weapon_tree.iter().map(|bone| hash40(bone)).collect(),
        blade
    })
}

// claude code: every model read so far, by fighter, costume and whether it's a custom moveset. the files don't change
// while the game runs, so each is read once
static mut BODY_MODELS: Vec<((u64, i32, bool), &'static BodyModel)> = Vec::new();

// what a fighter's model says. their place in BODY_MODELS is kept in BODY_MODEL for the match
pub unsafe fn body_model(boma: &mut BattleObjectModuleAccessor) -> &'static BodyModel {
    let place = VarModule::get_int(boma.object(), vars::common::instance::BODY_MODEL);
    if place > 0 {
        return BODY_MODELS[place as usize - 1].1;
    }
    let is_custom = config::is_custom_fighter(boma);
    let key = (boma.object().agent_kind_hash.hash, boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR), is_custom);
    let place = match BODY_MODELS.iter().position(|(seen, _)| *seen == key) {
        Some(place) => place,
        None => {
            let model = find_body(boma, is_custom);
            BODY_MODELS.push((key, Box::leak(Box::new(model))));
            BODY_MODELS.len() - 1
        }
    };
    VarModule::set_int(boma.object(), vars::common::instance::BODY_MODEL, place as i32 + 1);
    BODY_MODELS[place].1
}

// reads a fighter's model, then adds the few things the game's own models don't say about their fighters
unsafe fn find_body(boma: &mut BattleObjectModuleAccessor, is_custom: bool) -> BodyModel {
    let kind = boma.kind();
    let read = open_model(boma).and_then(|(mut file, skeleton)| read_body(&mut file, skeleton));
    if read.is_none() {
        crate::log(&format!("[Divergence] aura: couldn't read the model of fighter kind {:#x}, costume {}", kind, boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_COLOR)));
    }
    let mut model = read.unwrap_or(BodyModel { bones: BODY_HANDS | BODY_FEET | BODY_WAIST | BODY_HIP, ..Default::default() });
    if is_custom {
        return model;
    }
    if kind == *FIGHTER_KIND_PICKEL {
        // his blocky model names no hand or foot, but his skeleton has them
        model.bones |= BODY_HANDS | BODY_FEET;
    } else if kind == *FIGHTER_KIND_EFLAME || kind == *FIGHTER_KIND_ELIGHT {
        // their sword is an article, always in hand
        model.bones |= BODY_SWORD;
        model.blade = Some((hash40("sword1"), [if kind == *FIGHTER_KIND_EFLAME { 5.7 } else { 5.4 }, 0.0, 0.0]));
    } else if kind == *FIGHTER_KIND_MIISWORDSMAN && model.weapons.is_empty() {
        // a Mii's model may not be in the usual place
        model.bones |= BODY_SWORD;
        model.weapons.push(hash40("haver"));
        model.weapon_tree.push(hash40("haver"));
        model.blade = Some((hash40("haver"), [0.0, 4.9, 0.0]));
    } else if [
        *FIGHTER_KIND_NESS, *FIGHTER_KIND_LUCAS, *FIGHTER_KIND_PEACH, *FIGHTER_KIND_DAISY, *FIGHTER_KIND_DIDDY, *FIGHTER_KIND_MURABITO,
        *FIGHTER_KIND_SHIZUE, *FIGHTER_KIND_GAMEWATCH, *FIGHTER_KIND_SZEROSUIT, *FIGHTER_KIND_BAYONETTA
    ].contains(&kind) {
        // theirs only show in some moves, so effects go on the hands
        model.bones &= !BODY_SWORD;
    }
    model
}

// where an effect meant for a body part goes: the bones (0 = no second one) and the spot from there. a part the
// fighter doesn't have hands it down BODY_CHAIN
pub unsafe fn body_spot(boma: &mut BattleObjectModuleAccessor, part: i32) -> ([u64; 2], Vector3f) {
    let model = body_model(boma);
    let found = BODY_CHAIN.iter().copied().skip_while(|link| *link != part).find(|link| model.bones & *link != 0).unwrap_or(BODY_HIP);
    if let (BODY_SWORD, Some((joint, [x, y, z]))) = (found, model.blade) {
        return ([joint, 0], Vector3f::new(x, y, z));
    }
    let joints = match found {
        // R.O.B.'s, the only skeleton with no waist
        BODY_HANDS if model.bones & BODY_WAIST == 0 => [hash40("havel"), hash40("haver")],
        BODY_HANDS => [hash40("handl"), hash40("handr")],
        BODY_FEET => [hash40("footl"), hash40("footr")],
        BODY_WAIST => [hash40("waist"), 0],
        _ => [hash40("hip"), 0]
    };
    (joints, Vector3f::zero())
}
