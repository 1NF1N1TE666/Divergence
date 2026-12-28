// effect files: frees the extra ones smashline loads
use super::*;

const SLOTS: usize = 0x18000;
const SLOT_SIZE: usize = 0xa8;
const SLOT_COUNT: usize = 30;
const SLOT_USERS: usize = 0x98;
const SLOT_UNLOAD: usize = 0xa0;
const FIGHTER_HANDLES: std::ops::Range<i32> = 0x300..0x400;
const TRANSPLANT_HANDLE: i32 = 2000;

// claude code: the game has room for 30 effect files. smashline loads a fighter's transplant file beside
// its own (same handle + 2000), but nothing ever let go of it: each fighter with one kept a slot until
// the game closed, and once all 30 were taken the next fighter's own effects didn't load. this point is
// where a file's last user leaves (13.0.5), with the table already locked: a fighter's takes its
// transplant along, the way the game marks any other file for unloading
#[skyline::hook(offset = 0x3563df8, inline)]
unsafe fn unload_transplant(ctx: &mut skyline::hooks::InlineCtx) {
    let slots = ctx.registers[20].x() as usize + SLOTS;
    let handle = *((slots + ctx.registers[8].x() as usize * SLOT_SIZE) as *const i32);
    if !FIGHTER_HANDLES.contains(&handle) {
        return;
    }
    for index in 0..SLOT_COUNT {
        let slot = slots + index * SLOT_SIZE;
        let users = (slot + SLOT_USERS) as *mut i32;
        if *(slot as *const i32) == handle + TRANSPLANT_HANDLE && *users > 0 {
            *users = 0;
            *((slot + SLOT_UNLOAD) as *mut u8) = 1;
            crate::log(&format!("[Divergence] effects: transplant of {:#x} unloaded (slot {})", handle, index));
        }
    }
}

pub fn install() {
    skyline::install_hooks!(unload_transplant);
}
