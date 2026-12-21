// claude code: what's on a player's damage card above the damage, read while the match runs, so the monado arts HUD
// (fighters/common/src/modes) sits just over or under it. each frame the card's own panes are walked: whatever shows and isn't the
// card itself (its portrait, name, digits, stocks) is a gauge, the game's or a mod's, and only what's under the arts counts.
// where a moveset's gauge picture starts inside its pane comes from hud_outlines.rs
use std::sync::atomic::{AtomicUsize, Ordering};
use skyline::hooks::InlineCtx;
use crate::hud_outlines::{Outline, COLUMNS, OUTLINES};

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
    if let Some(place) = text(&name).strip_prefix('p').and_then(|place| place.parse::<usize>().ok()) {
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

// a pane's name, without the 0 bytes after it
fn text(name: &[u8]) -> &str {
    let end = name.iter().position(|byte| *byte == 0).unwrap_or(name.len());
    std::str::from_utf8(&name[..end]).unwrap_or("")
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
    unsafe fn name(self) -> [u8; 24] { self.read(0xB0) }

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
        if text(&self.name()) == name {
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
        let name = text(&name);
        if !is_own && CARD_PANES.iter().any(|own| name.starts_with(own)) {
            return;
        }
        let part = self.outlines.iter().map(|outline| outline.0.as_str()).find(|part| *part == name).or(part);
        // past a part, a name like the card's is the part's own
        let is_own = is_own || pane.kind() == self.undrawn[0];
        self.cover_pane(pane, part, name, covered);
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
        .flat_map(|(from, to)| [from - ARTS_GAP, to + ARTS_GAP])
        .chain(std::iter::once(0.0))
        .filter(|height| (ARTS_LOWEST..=ARTS_HIGHEST).contains(height) && is_free(*height, ARTS_GAP - 0.01))
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap_or(0.0);
    Some((best, is_free(now, 0.0)))
}
