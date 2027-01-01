// Header's soccer ball for its customs, and the color of Sweeping Sun Salutation's sun. the ball is an item, not an article: customs 2 and 3 use Dionysus clones of it
// (item_params.rs). its code always reads row 0 of param_wiifitball (vl.prc) with no owner, so the hooks here move that
// list to the clone's row while the ball's own code runs, and every number comes from the usual vl.prcxml rows
use super::*;
use config::Special;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::A64HookFunction;

// runs a piece of this fighter's code with the ball's list at their custom's row
unsafe fn with_ball_row<T>(fighter: *mut BattleObjectModuleAccessor, run: impl FnOnce() -> T) -> T {
    item_params::with_row(*ITEM_KIND_WIIFITBALL, config::custom_number(fighter, Special::Side) as usize - 1, run)
}

// the ball's spawn: its place, speed and scale
#[skyline::hook(offset = 0x12ad470)]
unsafe fn wiifitball_spawn(article: u64, fighter: *mut BattleObjectModuleAccessor) -> u64 {
    with_ball_row(fighter, || original!()(article, fighter))
}

// the sun's ball as it is made: Sweeping Sun Salutation's is blue from its first frame, and grows with the charge like
// the usual one. x0 = the sun's effect module, with its owner at + 8, x1 = the effect
#[skyline::hook(offset = 0x35325ec, inline)]
unsafe fn sunbullet_ball(ctx: &mut skyline::hooks::InlineCtx) {
    let sun = *(ctx.registers[0].x() as *const *mut BattleObjectModuleAccessor).add(1);
    if config::custom_number(sun, Special::Neutral) == 3 {
        ctx.registers[1].set_x(hash40("wiifit_taiyo_bullet_blue"));
    }
}

// the header touching a ball: its power from the ball's damage taken
#[skyline::hook(offset = 0x12ae900)]
unsafe fn wiifit_heading_hit(vtable: u64, fighter: *mut BattleObject, event: u64, other: u64) -> u64 {
    with_ball_row((*fighter).module_accessor, || original!()(vtable, fighter, event, other))
}

// native reads of the ball's gravity, fall speed, bounces
#[skyline::hook(offset = 0x16784a0)]
unsafe fn wiifitball_param(handler: u64, ball: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*ball).module_accessor, || original!()(handler, ball, key, value))
}

// the ball bouncing off a fighter or the stage: the life it loses
#[skyline::hook(offset = 0x1678620)]
unsafe fn wiifitball_bounce(handler: u64, ball: *mut BattleObject, speed: u64, kind: i32) -> u64 {
    item_params::with_item_row((*ball).module_accessor, || original!()(handler, ball, speed, kind))
}

// the ball's own lua answers to being hit, bouncing and being told to act, in lua2cpp_item: (offset, its first
// instruction, so another game version's nro is left alone)
type BallNotify = unsafe extern "C" fn(&mut L2CAgentBase, u64, u64, u64) -> L2CValue;
const NOTIFIES: [(usize, u32); 4] = [(0x871780, 0xd100c3ff), (0x8717e0, 0xd10183ff), (0x871b50, 0xd10303ff), (0x8720c0, 0xd10403ff)];
static mut ORIGINALS: [Option<BallNotify>; 4] = [None; 4];

unsafe extern "C" fn ball_notify<const INDEX: usize>(ball: &mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
    item_params::with_item_row(ball.module_accessor, || ORIGINALS[INDEX].unwrap()(ball, a, b, c))
}

// hooks them once the item nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name != "item" {
        return;
    }
    unsafe {
        let base = (*info.module.ModuleObject).module_base as usize;
        let hooks: [BallNotify; 4] = [ball_notify::<0>, ball_notify::<1>, ball_notify::<2>, ball_notify::<3>];
        for (index, (offset, word)) in NOTIFIES.iter().enumerate() {
            if *((base + offset) as *const u32) == *word {
                A64HookFunction((base + offset) as *const _, hooks[index] as *const _, &raw mut ORIGINALS[index] as *mut _);
            }
        }
    }
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_WIIFITBALL,
        owner: *FIGHTER_KIND_WIIFIT,
        special: Special::Side,
        clones: &["wiifitball_huge", "wiifitball_weighted"],
        fighter: 0xb60,
        list: 0x120,
        row_size: 0xb8,
        attack: None,
        update: None
    });
    skyline::install_hooks!(
        wiifitball_spawn,
        wiifit_heading_hit,
        wiifitball_param,
        wiifitball_bounce,
        sunbullet_ball
    );
    skyline::nro::add_hook(nro_hook);
}
