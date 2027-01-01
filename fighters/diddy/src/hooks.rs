// Diddy's peanuts and bananas for his customs. customs 2 and 3 throw Dionysus clones of these items (item_params.rs), so
// one stays the custom it was thrown as whoever holds it later. the peanut's size is row 0 of param_diddypeanuts
// (vl.prc), so its reader is moved to the clone's row. a banana has no list, only its hitboxes change
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use smash_rs::app::{AttackData, CollisionSoundAttr};

// a custom banana's hit: damage, angle, knockback growth, base knockback, hitlag
type Slip = (f32, i32, i32, i32, f32);

// customs 2 and 3, each thrown and then stepped on
const BANANAS: [[Slip; 2]; 2] = [
    [(0.0, 361, 70, 15, 0.5), (1.0, 361, 78, 30, 1.5)],
    [(0.0, 87, 70, 85, 1.0), (1.0, 87, 70, 98, 1.0)],
];

// Jumbo Peanuts' peanut hits harder, from a bigger shell. Exploding Popgun has no peanut
unsafe fn peanut_attack(_peanut: &mut BattleObjectModuleAccessor, row: usize, data: &mut AttackData) -> bool {
    if row == 2 {
        data.power = 8.5;
        data.r_eff = 85;
        data.r_add = 40;
        data.size *= 1.52;
        data.stop_frame = 1.0;
        data.sub_shield = 5;
    }
    true
}

// the bananas' hitboxes: the one waiting on the ground sits under the banana. Shocking Banana Peel paralyzes and sparks
// in the air, Battering Banana Peel launches up, and neither trips
unsafe fn banana_attack(banana: &mut BattleObjectModuleAccessor, row: usize, data: &mut AttackData) -> bool {
    if row == 0 || row > BANANAS.len() {
        return true;
    }
    let on_ground = data.offset.y < -2.0;
    let (power, angle, growth, base, hitlag) = BANANAS[row - 1][on_ground as usize];
    data.power = power;
    data.vector = angle;
    data.r_eff = growth;
    data.r_fix = 0;
    data.r_add = base;
    data.stop_frame = hitlag;
    data.attr = smash_rs::phx::Hash40(hash40("collision_attr_normal"));
    if row == 1 {
        data.attr = smash_rs::phx::Hash40(hash40("collision_attr_paralyze"));
        data.sound_attr = CollisionSoundAttr::Elec;
        if !on_ground {
            let sparks = Hash40::new("sys_damage_elec");
            EffectModule::kill_kind(banana, sparks, false, true);
            EffectModule::req_follow(banana, sparks, Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 0.6, true, 0, 0, 0, 0, 0, false, false);
        }
    }
    true
}

// the peanut's size, for each number of the item it scales
#[skyline::hook(offset = 0x165c2e0)]
unsafe fn peanut_params(handler: u64, peanut: *mut BattleObject, key: i32, value: *mut f32) -> u64 {
    item_params::with_item_row((*peanut).module_accessor, || original!()(handler, peanut, key, value))
}

pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_DIDDYPEANUTS,
        owner: *FIGHTER_KIND_DIDDY,
        special: Special::Neutral,
        clones: &["diddypeanuts_popgun", "diddypeanuts_jumbo"],
        fighter: 0x8f8,
        list: 0x168,
        row_size: 0x4,
        attack: Some(peanut_attack),
        update: None
    });
    item_params::register(ItemRows {
        kind: *ITEM_KIND_BANANA,
        owner: *FIGHTER_KIND_DIDDY,
        special: Special::Down,
        clones: &["banana_shocking", "banana_battering"],
        fighter: 0,
        list: 0,
        row_size: 0,
        attack: Some(banana_attack),
        update: None
    });
    skyline::install_hooks!(peanut_params);
}
