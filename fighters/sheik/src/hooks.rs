// Sheik's grenade for the customs. customs 2 and 3 throw Dionysus clones of the item (item_params.rs), which read their
// own row of param_explosionbomb (vl.prc). its hitboxes and its blast's timing are in the item's script, the same for
// every row, so those change here
use super::*;
use fighters::common::function_hooks::item_params::{self, ItemRows};
use smash_rs::app::{AttackData, AttackLRCheck, CollisionSoundLevel};

// customs 2 and 3's blast: damage, angle, knockback growth, base knockback, size, hitlag
const BLASTS: [(f32, i32, i32, i32, f32, f32); 2] = [
    (4.0, 160, 20, 100, 11.4, 1.8),
    (5.0, 25, 100, 65, 9.6, 1.2),
];

// where each one's blast animation starts. the usual one pulls foes in until frame 18 and blows up at 21
const BLAST_STARTS: [f32; 2] = [19.0, 18.0];

// the grenade's hitboxes. Gravity Grenade's wire does no damage and its blast throws foes in to its middle, Skimming
// Grenade hits harder on the wire. neither pulls foes in with wind
unsafe fn grenade_attack(_grenade: &mut BattleObjectModuleAccessor, row: usize, data: &mut AttackData) -> bool {
    if row == 0 || row > BLASTS.len() {
        return true;
    }
    if data.power == 0.0 {
        return false;
    }
    if data.power == 1.0 {
        if row == 1 {
            data.power = 0.0;
            data.r_eff = 0;
            data.r_fix = 0;
            data.no_stop = true;
            data.no_effect = true;
        } else {
            data.power = 2.0;
            data.vector = 45;
            data.r_fix = 50;
            data.size = 1.4;
        }
    } else if data.power == 13.0 {
        let (power, angle, growth, base, size, hitlag) = BLASTS[row - 1];
        data.power = power;
        data.vector = angle;
        data.r_eff = growth;
        data.r_add = base;
        data.size = size;
        data.stop_frame = hitlag;
        data.sound_level = CollisionSoundLevel::Medium;
        if row == 1 {
            data.lr_check = AttackLRCheck::Pos;
        }
    }
    true
}

// skips the blast animation's pull, and puffs dust where Skimming Grenade skips off the ground
unsafe fn grenade_update(grenade: &mut BattleObjectModuleAccessor, row: usize) {
    if row == 0 || row > BLAST_STARTS.len() {
        return;
    }
    if MotionModule::motion_kind(grenade) == hash40("born") {
        if MotionModule::frame(grenade) < BLAST_STARTS[row - 1] {
            EffectModule::kill_kind(grenade, Hash40::new("sheik_sakuretu_wind"), false, true);
            MotionModule::change_motion(grenade, Hash40::new("born"), BLAST_STARTS[row - 1], 1.0, false, 0.0, false, false);
            if row == 1 {
                let pos = *PostureModule::pos(grenade);
                EffectModule::req(grenade, Hash40::new("sheik_sakuretu_wind_fire"), &pos, &Vector3f::zero(), 1.0, 0, -1, false, 0);
            }
        }
    } else if row == 2 && GroundModule::is_touch(grenade, *GROUND_TOUCH_FLAG_DOWN as u32)
    && KineticModule::get_sum_speed_y(grenade, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) > 0.1 {
        let pos = *PostureModule::pos(grenade);
        EffectModule::req(grenade, Hash40::new("sys_landing_smoke_s"), &pos, &Vector3f::zero(), 0.8, 0, -1, false, 0);
    }
}

// makes the clones
pub fn install() {
    item_params::register(ItemRows {
        kind: *ITEM_KIND_EXPLOSIONBOMB,
        owner: *FIGHTER_KIND_SHEIK,
        special: Special::Side,
        clones: &["explosionbomb_gravity", "explosionbomb_skimming"],
        fighter: 0x3f0,
        list: 0x108,
        row_size: 0x3c,
        attack: Some(grenade_attack),
        update: Some(grenade_update)
    });
}
