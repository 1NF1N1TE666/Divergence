// hooks for Hero: his command menu and Hocus Pocus never give a permanent spell, by edit or by mode, and his no_mana edit
use super::*;
use crate::fighters::common::modes::hero_installs::*;

const COMMAND_COUNT: usize = 21;

// one draw of the menu, as the game lays it out: which commands it may still pick, then their weights (not listed here)
#[repr(C)]
struct CommandDraw {
    total: i32,
    can_draw: [u8; COMMAND_COUNT]
}

// fills in the weights before each of the menu's draws (main 0x857dd0, from special_lw_open_command). a command that can't be
// drawn gets none, so the other spells fill all four spots
#[skyline::hook(offset = 0x857dd0)]
unsafe fn brave_command_weights(fighter: &mut Fighter, commands: u64, draw: &mut CommandDraw) {
    let boma = &mut *fighter.battle_object.module_accessor;
    for (install, command) in [
        (OOMPH, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND12_ATTACK_UP),
        (PSYCH_UP, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND21_CHARGE),
        (ACCELERATLE, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND11_SPEED_UP),
        (BOUNCE, *FIGHTER_BRAVE_SPECIAL_LW_COMMAND13_REFLECT),
    ] {
        if is_perma_install(boma, install) {
            draw.can_draw[command as usize] = 0;
        }
    }
    original!()(fighter, commands, draw)
}

// the weight of one of Hocus Pocus's results, in his loaded params (the list at +0x378 of what FighterParamAccessor2 has at 0x1298)
unsafe fn various_weight(kind: i32) -> *mut i32 {
    let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
    let accessor = *((text + 0x52bc3b0) as *const usize);
    let params = *((accessor + 0x1298) as *const usize);
    let weights = *((params + 0x378) as *const usize);
    (weights + kind as usize * 0x30) as *mut i32
}

// a command picked from the menu (main 0x859f20, FighterSpecializer_Brave::special_lw_decide_command). Hocus Pocus rolls what it
// does in here: a permanent spell weighs nothing for the call
#[skyline::hook(offset = 0x859f20)]
unsafe fn brave_decide_command(fighter: &mut Fighter, command: i32, index: i32) {
    let boma = &mut *fighter.battle_object.module_accessor;
    if command != *FIGHTER_BRAVE_SPECIAL_LW_COMMAND15_VARIOUS || !has_perma_install(boma) {
        return original!()(fighter, command, index);
    }
    let mut kept = [None; 4];
    for (slot, (install, kind)) in kept.iter_mut().zip([
        (OOMPH, *FIGHTER_BRAVE_SPECIAL_LW_VARIOUS_KIND_COMMAND_ATTACK_UP),
        (PSYCH_UP, *FIGHTER_BRAVE_SPECIAL_LW_VARIOUS_KIND_COMMAND_CHARGE),
        (ACCELERATLE, *FIGHTER_BRAVE_SPECIAL_LW_VARIOUS_KIND_COMMAND_SPEED_UP),
        (BOUNCE, *FIGHTER_BRAVE_SPECIAL_LW_VARIOUS_KIND_COMMAND_REFLECT),
    ]) {
        if is_perma_install(boma, install) {
            let weight = various_weight(kind);
            *slot = Some((weight, *weight));
            *weight = 0;
        }
    }
    original!()(fighter, command, index);
    for &(weight, value) in kept.iter().flatten() {
        *weight = value;
    }
}

// MP coming back, by time or on hit (main 0x853890, FighterSpecializer_Brave::add_sp)
#[skyline::hook(offset = 0x853890)]
unsafe fn brave_add_sp(fighter: &mut Fighter, amount: f32) {
    let amount = if config::has_lone_edit(fighter.battle_object.module_accessor, "no_mana", "perma_mana") { amount.min(0.0) } else { amount };
    original!()(fighter, amount)
}

pub fn install() {
    skyline::install_hooks!(brave_command_weights, brave_decide_command, brave_add_sp);
}
