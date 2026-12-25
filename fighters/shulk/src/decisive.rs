// Decisive Monado Arts (neutral special custom 2): while an art runs, Shulk's native arts tick (main 0x11651e0)
// is told his status can't take the wheel, so holding B never opens it and the triple-press cancel never fires
use super::*;

// true for Shulk with Decisive picked and an art on (FLAG_SPECIAL_N_ACTIVE, set by the native art start 0x116b880)
unsafe fn decisive_locked(boma: *mut BattleObjectModuleAccessor) -> bool {
    WorkModule::is_flag(boma, *FIGHTER_SHULK_INSTANCE_WORK_ID_FLAG_SPECIAL_N_ACTIVE)
    && utility::get_kind(&mut *boma) == *FIGHTER_KIND_SHULK
    && config::custom_number(boma, Special::Neutral) == 2
}

// hold-B wheel open: the "status can take the wheel" check (0x116a3d0) answers false
#[skyline::hook(offset = 0x1166178, inline)]
unsafe fn shulk_decisive_wheel_open(ctx: &mut skyline::hooks::InlineCtx) {
    // boma of the tick's fighter object (x21 holds it at both sites; boma at +0x20)
    if decisive_locked(*((ctx.registers[21].x() + 0x20) as *const *mut BattleObjectModuleAccessor)) {
        ctx.registers[0].set_x(0);
    }
}

// triple-press cancel: same check answers false, so only the art's own timer ends it
#[skyline::hook(offset = 0x1167130, inline)]
unsafe fn shulk_decisive_cancel(ctx: &mut skyline::hooks::InlineCtx) {
    // boma of the tick's fighter object (x21 holds it at both sites; boma at +0x20)
    if decisive_locked(*((ctx.registers[21].x() + 0x20) as *const *mut BattleObjectModuleAccessor)) {
        ctx.registers[0].set_x(0);
    }
}

pub fn install() {
    skyline::install_hooks!(shulk_decisive_wheel_open, shulk_decisive_cancel);
}
