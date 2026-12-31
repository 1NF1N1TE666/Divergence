// keeps Kirby's Inhale custom. the game drops his copy ability at many points (a hit, a KO, even with none held), and
// each time it writes the match's own neutral special number over his, which put the usual Inhale back
use super::*;
use skyline::hooks::InlineCtx;

// the number about to be written. x20 = Kirby, w1 = the number
#[skyline::hook(offset = 0xb96aa4, inline)]
unsafe fn kirby_copy_lost(ctx: &mut InlineCtx) {
    let kirby = ctx.registers[20].x() as *mut BattleObjectModuleAccessor;
    let number = config::picked_number(kirby, Special::Neutral);
    if number != 1 {
        ctx.registers[1].set_x(number as u64 - 1);
    }
}

pub fn install() {
    skyline::install_hooks!(kirby_copy_lost);
}
