// R.O.B.'s gyro and reflector for the customs. customs 2 and 3 fire Dionysus clones of the gyro (item_params.rs), which read
// their own row of param_itemgyro (vl.prc). its hitboxes are in the item's script, the same for every row, so those
// change here. the reflector is made once with R.O.B., from row 0 of reflector_armspin, so Reflector Arm reshapes it
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use smash_rs::app::{AttackData, CollisionSoundAttr};

// a reflector's shape as the game stores it: two points from a bone, and a size
#[repr(C)]
struct ReflectorShape {
    offset_1: [f32; 4],
    offset_2: [f32; 4],
    size: f32,
    unk: u32,
    node: u64,
    shape_type: u16
}

// the game's own way to change a live reflector's shape. the module is the fighter's ReflectorModule
#[skyline::from_offset(0x4c5af0)]
unsafe fn set_reflector_shape(module: *mut u64, id: i32, shape: *const ReflectorShape, group: i32);

// Reflector Arm's reflector: around the whole body instead of one arm, and it sends shots back stronger and faster
pub unsafe fn reflector_arm(robot: *mut BattleObjectModuleAccessor) {
    let group = *FIGHTER_REFLECTOR_GROUP_EXTEND;
    let shape = ReflectorShape {
        offset_1: [0.0, 9.3, 10.0, 0.0],
        offset_2: [0.0, 9.3, -10.0, 0.0],
        size: 10.2,
        unk: 0,
        node: hash40("top"),
        shape_type: 2
    };
    set_reflector_shape(*((robot as *const u8).add(0x108) as *const *mut u64), 0, &shape, group);
    ReflectorModule::set_attack_mul(robot, 1.8, group);
    ReflectorModule::set_speed_mul(robot, 1.5, group);
}

// Fire Gyro burns, Slip Gyro trips
unsafe fn gyro_attack(_gyro: &mut BattleObjectModuleAccessor, row: usize, data: &mut AttackData) -> bool {
    if row == 1 {
        data.attr = smash_rs::phx::Hash40(hash40("collision_attr_fire"));
        data.sound_attr = CollisionSoundAttr::Fire;
    } else if row == 2 {
        data.slip = 1.0;
    }
    true
}

// what a custom gyro trails while it can still hit: fire and dark smoke, or a purple ring of wind
unsafe fn gyro_update(gyro: &mut BattleObjectModuleAccessor, row: usize) {
    if row == 0 || !AttackModule::is_attack(gyro, 0, false) || smash::app::sv_math::rand(hash40("item"), 6) != 0 {
        return;
    }
    let (trail, size, rgb) = if row == 1 { ("sys_damage_fire", 0.6, [1.0, 1.0, 1.0]) } else { ("robot_gyro_wind", 0.5, [0.45, 0.35, 1.0]) };
    let effect = EffectModule::req_follow(gyro, Hash40::new(trail), Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), size, true, 0, 0, 0, 0, 0, false, false);
    EffectModule::set_rgb(gyro, effect as u32, rgb[0], rgb[1], rgb[2]);
}

// the gyro's speed and bounces
#[skyline::hook(offset = 0x166fa30)]
unsafe fn gyro_params(handler: u64, gyro: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*gyro).module_accessor, || original!()(handler, gyro, key, value))
}

// makes the clones
pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_ROBOTGYRO,
        owner: *FIGHTER_KIND_ROBOT,
        special: Special::Down,
        clones: &["robotgyro_fire", "robotgyro_slip"],
        fighter: 0xa48,
        list: 0x158,
        row_size: 0x38,
        attack: Some(gyro_attack),
        update: Some(gyro_update)
    });
    skyline::install_hooks!(gyro_params);
}
