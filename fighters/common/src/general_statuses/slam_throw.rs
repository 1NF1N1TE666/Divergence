// claude code: slam throws. a throw whose effect script draws the ground slam ring as it lets go spikes the foe at its own
// angle mirrored downward. a floor bounce mirrors it back up (damage.rs). off the ground the ring itself isn't drawn: there's
// nothing there to slam them against. a thrower landing from a leap draws the same ring, with the foe held up off the floor
use super::*;

// the ring has to come out this close to the release: an earlier one is a stomp or a hop partway through the throw
const RING_FRAMES: f32 = 12.0;
// how far over the thrower's hip a slammed foe's hip can be. slams have it under 7.5 as the ring comes out or as the throw hits,
// K. Rool's and Incineroar's up throws over 10 at both
const SLAM_HIP_GAP: f32 = 8.0;

// how far the foe's hip is over the thrower's
unsafe fn hip_gap(thrower: *mut BattleObjectModuleAccessor, foe: *mut BattleObjectModuleAccessor) -> f32 {
    joint_pos(foe, Hash40::new("hip"), true).y - joint_pos(thrower, Hash40::new("hip"), true).y
}

// notes the motion frame a throw draws a slam ring on. false = a ring in midair, not to be drawn
unsafe fn note_ring(lua_state: u64) -> bool {
    let boma = &mut *sv_system::battle_object_module_accessor(lua_state);
    if !boma.is_fighter() || !boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_THROW, *FIGHTER_STATUS_KIND_THROW_KIRBY]) {
        return true;
    }
    let effect = L2CAgent::new(lua_state).pop_lua_stack(1).get_hash().hash;
    if effect != smash::hash40("sys_crown") && effect != smash::hash40("sys_quake") {
        return true;
    }
    VarModule::set_float(boma.object(), vars::common::status::THROW_RING_FRAME, MotionModule::frame(boma) + 1.0);
    // a foe already let go of is measured as the throw hits (slam_meteor)
    let foe_id = LinkModule::get_node_object_id(boma, *LINK_NO_CAPTURE) as u32;
    let gap = if foe_id != *BATTLE_OBJECT_ID_INVALID as u32 && sv_battle_object::is_active(foe_id) {
        hip_gap(boma, sv_battle_object::module_accessor(foe_id))
    } else {
        f32::MAX
    };
    VarModule::set_float(boma.object(), vars::common::status::THROW_RING_GAP, gap);
    // the touch flag and the situation can both be wrong on a throw in the air (slide_off.rs), so the floor is looked for
    let start = Vector2f{ x: PostureModule::pos_x(boma), y: PostureModule::pos_y(boma) + 2.0 };
    ray_hit(boma, &start, &Vector2f{ x: 0.0, y: -4.0 }).is_some()
}

// the three effect commands throws draw the ring with
#[skyline::hook(replace = smash::app::sv_animcmd::EFFECT)]
unsafe fn effect_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::LANDING_EFFECT)]
unsafe fn landing_effect_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

#[skyline::hook(replace = smash::app::sv_animcmd::LANDING_EFFECT_FLIP)]
unsafe fn landing_effect_flip_ring(lua_state: u64) {
    if note_ring(lua_state) {
        original!()(lua_state);
    }
}

// a hit landed on `foe` (modes/crit.rs crit_damage_hook, before its knockback is worked out): a slam throw's angle is mirrored
// downward, in the attack module's own data, which the knockback is read from
pub unsafe fn slam_meteor(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) {
    if !is_abs || foe.is_null() || !sv_battle_object::is_active(attacker_id) {
        return;
    }
    let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
    if !attacker.is_fighter() {
        return;
    }
    let ring = VarModule::get_float(attacker.object(), vars::common::status::THROW_RING_FRAME);
    let gap = VarModule::get_float(attacker.object(), vars::common::status::THROW_RING_GAP);
    if ring == 0.0
    || !(0.0..=RING_FRAMES).contains(&(MotionModule::frame(attacker) + 1.0 - ring))
    || gap.min(hip_gap(attacker, foe)) > SLAM_HIP_GAP {
        return;
    }
    let data = AttackModule::attack_data(attacker, id, is_abs) as *mut smash_rs::app::AttackData;
    if data.is_null() {
        return;
    }
    // the Sakurai angle launches at 38
    let angle = if (*data).vector == 361 { 38 } else { (*data).vector };
    if (1..180).contains(&angle) {
        (*data).vector = 360 - angle;
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(
        effect_ring,
        landing_effect_ring,
        landing_effect_flip_ring
    );
}
