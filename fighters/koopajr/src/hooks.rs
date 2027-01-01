// Bowser Jr.'s Mechakoopa and cannonball for his customs. a Mechakoopa is an item anyone can grab: customs 2 and 3 make
// Dionysus clones of it (item_params.rs), so it stays the custom it was made as. its code always reads row 0 of
// param_mechakoopa (vl.prc), so the hooks here move that list to the clone's row while its own code runs
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use skyline::hooks::A64HookFunction;

// Big Mechakoopa's size
const BIG: f32 = 1.6;

// what the explosion does for customs 2 and 3: damage, angle, knockback growth, base knockback, size, hitlag
const BLASTS: [(f32, i32, i32, i32, f32, f32); 2] = [
    (4.0, 85, 72, 61, 10.0, 1.5),
    (15.0, 50, 66, 49, 11.0, 1.0),
];

// its hitboxes are in the item's script, the same for every row, so the customs' numbers go in here.
// the game puts an item back to its usual size when it is let go, so the big one grows again with each hitbox
unsafe fn mechakoopa_attack(mechakoopa: &mut BattleObjectModuleAccessor, row: usize, data: &mut smash_rs::app::AttackData) -> bool {
    if row == 0 || row > BLASTS.len() {
        return true;
    }
    if row == 2 {
        PostureModule::set_scale(mechakoopa, BIG, false);
    }
    let status = StatusModule::status_kind(mechakoopa);
    if status != *ITEM_STATUS_KIND_BORN {
        data.power = 1.0;
        if row == 1 {
            data.r_fix = 50;
        }
        // the big one only hits when thrown. sent out, walking or falling it goes through people
        return row == 1 || ![
            *ITEM_MECHAKOOPA_STATUS_KIND_INJECTION,
            *ITEM_MECHAKOOPA_STATUS_KIND_MOVE,
            *ITEM_STATUS_KIND_FALL
        ].contains(&status);
    }
    let (power, angle, growth, base, size, hitlag) = BLASTS[row - 1];
    data.power = power;
    data.vector = angle;
    data.r_eff = growth;
    data.r_fix = 0;
    data.r_add = base;
    data.size = if row == 2 && data.no_scale { size * BIG } else { size };
    data.stop_frame = hitlag;
    true
}

// Impatient Mechakoopa's flight out of the car: a hop up at its start, and a hitbox from frame 5. the usual one has none
// there, since its script waits longer than its animation lasts. the throw script makes the same hitbox at once, so that
// animation plays for a frame, and the flight goes on where it was
unsafe fn mechakoopa_update(mechakoopa: &mut BattleObjectModuleAccessor, row: usize) {
    if row != 1 || StatusModule::status_kind(mechakoopa) != *ITEM_MECHAKOOPA_STATUS_KIND_INJECTION {
        return;
    }
    if MotionModule::motion_kind(mechakoopa) == hash40("throw") {
        MotionModule::change_motion(mechakoopa, Hash40::new("injection"), 6.0, 1.0, false, 0.0, false, false);
        return;
    }
    let frame = MotionModule::frame(mechakoopa) as i32;
    if frame == 1 {
        KineticModule::add_speed(mechakoopa, &Vector3f { x: 0.0, y: 1.0, z: 0.0 });
    } else if frame == 5 {
        MotionModule::change_motion(mechakoopa, Hash40::new("throw"), 0.0, 1.0, false, 0.0, false, false);
    }
}

// Bowser Jr. making a Mechakoopa: its size. the item is behind the object's virtual at 0x38
#[skyline::hook(offset = 0xbe75a0)]
unsafe fn mechakoopa_spawn(object: *const usize, fighter: *mut BattleObjectModuleAccessor) -> u64 {
    let result = original!()(object, fighter);
    if config::custom_number(fighter, Special::Down) == 3 {
        let as_item: extern "C" fn(*const usize) -> *mut BattleObject = std::mem::transmute(*((*object + 0x38) as *const usize));
        PostureModule::set_scale((*as_item(object)).module_accessor, BIG, false);
    }
    result
}

// its gravity and falling speed
#[skyline::hook(offset = 0x1661570)]
unsafe fn mechakoopa_fall(handler: u64, mechakoopa: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*mechakoopa).module_accessor, || original!()(handler, mechakoopa, key, value))
}

// its lua answer to a hit, outside its statuses, in lua2cpp_item: (offset, its first instruction, so another game
// version's nro is left alone)
type Notify = unsafe extern "C" fn(&mut L2CAgentBase, u64, u64, u64) -> L2CValue;
const NOTIFY: (usize, u32) = (0x6f0290, 0xd101c3ff);
static mut ORIGINAL_NOTIFY: Option<Notify> = None;

unsafe extern "C" fn mechakoopa_notify(mechakoopa: &mut L2CAgentBase, a: u64, b: u64, c: u64) -> L2CValue {
    item_params::with_item_row(mechakoopa.module_accessor, || ORIGINAL_NOTIFY.unwrap()(mechakoopa, a, b, c))
}

// hooks it once the item nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name != "item" {
        return;
    }
    unsafe {
        let address = (*info.module.ModuleObject).module_base as usize + NOTIFY.0;
        if *(address as *const u32) == NOTIFY.1 {
            A64HookFunction(address as *const _, mechakoopa_notify as *const _, &raw mut ORIGINAL_NOTIFY as *mut _);
        }
    }
}

// the cannonball hitting someone: a bounce flag makes it hop off. customs 2 and 3 fly on through
#[skyline::hook(offset = 0x3425f40)]
unsafe fn cannonball_hit(vtable: u64, ball: *mut BattleObject, log: u32) -> u64 {
    let boma = (*ball).module_accessor;
    if config::custom_number(boma, Special::Neutral) != 1 {
        WorkModule::off_flag(boma, *WEAPON_KOOPAJR_CANNONBALL_INSTANCE_WORK_ID_FLAG_HOP);
    }
    original!()(vtable, ball, log)
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_MECHAKOOPA,
        owner: *FIGHTER_KIND_KOOPAJR,
        special: Special::Down,
        clones: &["mechakoopa_impatient", "mechakoopa_big"],
        fighter: 0xd20,
        list: 0x198,
        row_size: 0x54,
        attack: Some(mechakoopa_attack),
        update: Some(mechakoopa_update)
    });
    skyline::install_hooks!(mechakoopa_spawn, mechakoopa_fall, cannonball_hit);
    skyline::nro::add_hook(nro_hook);
}
