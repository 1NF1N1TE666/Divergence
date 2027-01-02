use super::*;

// claude code: aura mode, Lucario's Aura for everyone but Lucario, who keeps his own. worked out the way the game works out
// his: from percent, times Stock Aura, held between 0.6x and 1.8x (his vl.prc's param_aurapower, copied here since other
// fighters can't read it). stamina matches use damage taken. it multiplies:
// - damage: every hitbox of theirs and their articles' (function_hooks/hits.rs), and power a status sets later (set_power_hook)
// - projectiles: their size, from the first hitbox on (scale_projectile)
// - weapons that are part of the model: the bone they're on, read from the model itself (read_body)
// - articles: pinned to the fighter, or around for long like Luma, by their fighter's Aura every frame (size_article)
// - the hitboxes and grab boxes on those (weapon_hitbox, tether_grab)
// - items: size and damage, by their owner's Aura
// - how far attacks and specials carry
// `aura.min` holds it at 0%'s, without Stock Aura, Lucario's own too (fixed_aurapower)
pub unsafe fn is_aura_on() -> bool {
    config::modes().aura.is_some() && !is_results_screen()
}

// Lucario's own hand aura, his P_LucarioHadou set in the common bank (ef_common.eff), so every fighter has it loaded
const AURA_EFFECT: &str = "sys_lucario_hadou";

// these stay around, so their size and damage follow their owner's Aura every frame
const FOLLOWERS: [i32; 3] = [0xE6, 0x9D, 0x8A]; // ROSETTA_TICO, PIKMIN_PIKMIN, WARIO_WARIOBIKE

// Arsene isn't shot at anyone, so he doesn't take his size at a hitbox
const NOT_PROJECTILES: [i32; 1] = [0x1EC]; // JACK_DOYLE

// the one value a fighter's Aura is held at, None when it goes by percent and stocks: by Lucario's edit, or the mode's option
pub unsafe fn fixed_aurapower(boma: *mut BattleObjectModuleAccessor) -> Option<f32> {
    let is_min = config::has_edit(boma, "min_aura") || config::modes().aura == Some(config::Level::Min);
    if is_min { Some(VarModule::get_float((*boma).object(), vars::common::tuning::MIN_AURAPOWER)) } else { None }
}

// the percent half of the multiplier
fn percent_aura(object: *mut BattleObject, percent: f32) -> f32 {
    let percent = percent.clamp(0.0, VarModule::get_float(object, vars::common::tuning::MAX_DAMAGE));
    if percent <= VarModule::get_float(object, vars::common::tuning::BASIS_DAMAGE) {
        1.0 + (percent - VarModule::get_float(object, vars::common::tuning::BASIS_DAMAGE)) * (1.0 - VarModule::get_float(object, vars::common::tuning::MIN_AURAPOWER)) / VarModule::get_float(object, vars::common::tuning::BASIS_DAMAGE)
    } else {
        1.0 + (percent - VarModule::get_float(object, vars::common::tuning::BASIS_DAMAGE)) * (VarModule::get_float(object, vars::common::tuning::MAX_AURAPOWER) - 1.0) / (VarModule::get_float(object, vars::common::tuning::MAX_DAMAGE) - VarModule::get_float(object, vars::common::tuning::BASIS_DAMAGE))
    }
}

// fighters who get the mode: everyone but Lucario, who has the real thing
pub unsafe fn is_aura_fighter(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter() && boma.kind() != *FIGHTER_KIND_LUCARIO
}

// eases the Stock Aura multiplier toward the standings' target, like the game does
unsafe fn update_stock_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    let object = boma.object();
    let mut current = VarModule::get_float(object, vars::common::instance::AURA_STOCK_MUL);
    if current == 0.0 || boma.is_status(*FIGHTER_STATUS_KIND_ENTRY) {
        current = 1.0;
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_TARGET, 1.0);
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_STEP, 0.0);
    }
    // Stock Aura's target, and how many frames it eases over. like the game: only humans count (a CPU gets
    // none, and CPUs aren't counted against), rank is how many stocks they're ahead of last place plus how
    // many they're behind first place, held to -2..2. time and coin matches have no stocks to compare, so
    // they get none here
    let none = (1.0, VarModule::get_float(boma.object(), vars::common::tuning::STOCK_EASE_FRAMES));
    let manager = function_hooks::fighter_manager();
    let (target, frames) = if manager.is_null() || function_hooks::is_cpu(boma) {
        none
    } else {
        let own_entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
        let own_info = lua_bind::FighterManager::get_fighter_information(manager, FighterEntryID(own_entry));
        if own_info.is_null() {
            none
        } else {
            let own = lua_bind::FighterInformation::stock_count(own_info) as i32;
            let mut players = 1;
            let mut most = i32::MIN;
            let mut fewest = i32::MAX;
            for entry in 0..8 {
                if entry == own_entry || lua_bind::FighterManager::get_fighter_entry(manager, FighterEntryID(entry)) == 0 {
                    continue;
                }
                let info = lua_bind::FighterManager::get_fighter_information(manager, FighterEntryID(entry));
                if info.is_null() || lua_bind::FighterInformation::is_operation_cpu(info) {
                    continue;
                }
                let stocks = lua_bind::FighterInformation::stock_count(info) as i32;
                players += 1;
                most = most.max(stocks);
                fewest = fewest.min(stocks);
            }
            if players < 2 {
                none
            } else {
                let rank = ((own - fewest).max(0) + (own - most).min(0)).clamp(-2, 2) as f32;
                let half_players = players.min(4) as f32 / 2.0;
                let target = if rank > 0.0 {
                    1.0 - (1.0 - VarModule::get_float(boma.object(), vars::common::tuning::HANDI_MAX)) / 4.0 * rank * half_players
                } else {
                    1.0 - (VarModule::get_float(boma.object(), vars::common::tuning::HANDI_MIN) - 1.0) / 4.0 * rank * half_players
                };
                (target, VarModule::get_float(boma.object(), vars::common::tuning::STOCK_EASE_FRAMES) * half_players)
            }
        }
    };
    if (target - VarModule::get_float(object, vars::common::instance::AURA_STOCK_TARGET)).abs() > 0.0001 {
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_TARGET, target);
        VarModule::set_float(object, vars::common::instance::AURA_STOCK_STEP, (target - current).abs() / frames);
    }
    let step = VarModule::get_float(object, vars::common::instance::AURA_STOCK_STEP);
    current = if current < target { (current + step).min(target) } else { (current - step).max(target) };
    VarModule::set_float(object, vars::common::instance::AURA_STOCK_MUL, current);
    current
}

// a fighter's Aura right now (1.0 with the mode off, or for Lucario)
pub unsafe fn fighter_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if !is_aura_on() || !is_aura_fighter(boma) {
        return 1.0;
    }
    let aura = VarModule::get_float(boma.object(), vars::common::instance::AURA_POWER);
    if aura > 0.0 { aura } else { fixed_aurapower(boma).unwrap_or_else(|| percent_aura(boma.object(), DamageModule::damage(boma, 0))) }
}

// the fighter a weapon belongs to (the founder, past any weapons that made it), if it's an aura fighter
unsafe fn weapon_owner(boma: &mut BattleObjectModuleAccessor) -> Option<&'static mut BattleObjectModuleAccessor> {
    let owner = active_fighter(boma.get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32)?;
    if is_aura_fighter(owner) { Some(owner) } else { None }
}

// a weapon's Aura, its owner's the first time it's asked for. not when it spawns: it doesn't know its owner
// yet there (the ID reads 0, which is player 1), so everyone's weapons took player 1's
unsafe fn weapon_aura(boma: &mut BattleObjectModuleAccessor) -> f32 {
    // these stay around, so theirs is never kept
    if FOLLOWERS.contains(&boma.kind()) {
        return weapon_owner(boma).map_or(1.0, |owner| fighter_aura(owner));
    }
    if !VarModule::has_var_module(boma.object()) {
        return 1.0;
    }
    let aura = VarModule::get_float(boma.object(), vars::common::instance::AURA_POWER);
    if aura > 0.0 {
        return aura;
    }
    match weapon_owner(boma) {
        Some(owner) => {
            let aura = fighter_aura(owner);
            VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, aura);
            aura
        }
        None => 1.0
    }
}

// what a hitbox's damage gets multiplied by (hits.rs)
pub unsafe fn power_mul(boma: &mut BattleObjectModuleAccessor) -> f32 {
    if boma.is_fighter() {
        fighter_aura(boma)
    } else if is_aura_on() && boma.is_weapon() {
        weapon_aura(boma)
    } else {
        1.0
    }
}

// called as a weapon puts out a hitbox (hits.rs): the first time, its size takes its Aura. the scale
// is set back to itself, and the set_scale hook (below) does the multiplying. not while it's pinned to its
// fighter, where it has their Aura already (size_article)
pub unsafe fn scale_projectile(boma: &mut BattleObjectModuleAccessor) {
    // true for a weapon that can take its owner's Aura as a projectile
    if !(is_aura_on() && boma.is_weapon() && !FOLLOWERS.contains(&boma.kind()) && !NOT_PROJECTILES.contains(&boma.kind())
    && VarModule::has_var_module(boma.object()))
    || VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED)
    || pinned_owner(boma).is_some()
    || weapon_aura(boma) == 1.0 {
        return;
    }
    VarModule::on_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
    PostureModule::set_scale(boma, PostureModule::base_scale(boma), false);
}

// claude code: a size that follows Aura: (the size without it, the size with it). a size other than the last one set
// came from the game, so it's the new one to multiply, and the multiplier never stacks
fn follow_size(now: f32, base: f32, set: f32, aura: f32) -> (f32, f32) {
    let base = if set == 0.0 || (now - set).abs() > 0.0001 { now } else { base };
    (base, base * aura)
}

// claude code: the items out: object id, size without Aura, size with it. items have no VarModule of their own
static mut ITEM_SIZES: Vec<(u32, f32, f32)> = Vec::new();

// true while they're in an attack or a special. common statuses: the attacks above. the four specials.
// a fighter's own statuses (SPECIAL_N and up) count when they follow on from a move (AURA_IN_MOVE,
// carried from status to status by fighter_frame), or once they put out a hitbox (Ryu's command
// normals, Kazuya's moves out of crouch dash). crouch dash itself, Peach's float and the like follow
// on from plain movement and never attack, so they don't count
unsafe fn is_in_move(boma: &mut BattleObjectModuleAccessor) -> bool {
    let status_kind = boma.status();
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        // the attacks every fighter shares
        return [
            *FIGHTER_STATUS_KIND_ATTACK,
            *FIGHTER_STATUS_KIND_ATTACK_100,
            *FIGHTER_STATUS_KIND_ATTACK_DASH,
            *FIGHTER_STATUS_KIND_ATTACK_S3,
            *FIGHTER_STATUS_KIND_ATTACK_HI3,
            *FIGHTER_STATUS_KIND_ATTACK_LW3,
            *FIGHTER_STATUS_KIND_ATTACK_S4_START,
            *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD,
            *FIGHTER_STATUS_KIND_ATTACK_S4,
            *FIGHTER_STATUS_KIND_ATTACK_HI4_START,
            *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD,
            *FIGHTER_STATUS_KIND_ATTACK_HI4,
            *FIGHTER_STATUS_KIND_ATTACK_LW4_START,
            *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD,
            *FIGHTER_STATUS_KIND_ATTACK_LW4,
            *FIGHTER_STATUS_KIND_ATTACK_AIR
        ].contains(&status_kind);
    }
    [
        *FIGHTER_STATUS_KIND_SPECIAL_N,
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW
    ].contains(&status_kind)
    || VarModule::is_flag(boma.object(), vars::common::instance::AURA_IN_MOVE)
    || VarModule::is_flag(boma.object(), vars::common::status::AURA_STATUS_ATTACKED)
}

// the fighter an article is pinned to, if that's who it belongs to. the followers have their own size
unsafe fn pinned_owner(boma: &mut BattleObjectModuleAccessor) -> Option<&'static mut BattleObjectModuleAccessor> {
    if !boma.is_weapon() || FOLLOWERS.contains(&boma.kind()) || !LinkModule::is_model_constraint(boma) {
        return None;
    }
    let owner = weapon_owner(boma)?;
    let target = LinkModule::get_parent_object_id(boma, LinkModule::get_model_constraint_no(boma) as i32) as u32;
    // stuck on a foe, or on another article
    if sv_battle_object::is_active(target) && target != owner.object().battle_object_id {
        return None;
    }
    Some(owner)
}

// how many bones a fighter can have articles pinned to at once
const HELD_SLOTS: i32 = 3;

// the bones a fighter has articles pinned to now
unsafe fn held_joints(boma: &mut BattleObjectModuleAccessor) -> Vec<u64> {
    let mut joints = Vec::new();
    for slot in 0..HELD_SLOTS {
        if VarModule::get_int(boma.object(), vars::common::instance::HELD_FRAME + slot) > 0 {
            joints.push(VarModule::get_int64(boma.object(), vars::common::instance::HELD_JOINT + slot));
        }
    }
    joints
}

// claude code: the articles out: object id, and true once it has been seen active. a status line only runs on an article that has
// statuses, and Inkling's brush, blaster and slosher and many of the Animal Crossing props have none, so their fighter sizes them
static mut ARTICLES: Vec<(u32, bool)> = Vec::new();

// an article with statuses sizes itself too, after its own status, so its pose is this frame's
unsafe extern "C" fn aura_article_frame(weapon: &mut L2CWeaponCommon) {
    size_article(&mut *weapon.module_accessor);
}

// claude code: an article pinned to its fighter's model is as big as their Aura, from where it's pinned. one let go is a projectile
// from then on (scale_projectile), and one caught again gives that size up.
// the game has a size for a pin (CONSTRAINT_FLAG_OFFSET_SCALE), but only on one that copies the hand's whole matrix
// (CONSTRAINT_FLAG_MTX). most copy just its place and rotation, so those are switched over without the hand's size, and the
// size they had comes along: their own, times their animation's
unsafe fn size_article(boma: &mut BattleObjectModuleAccessor) {
    if !is_aura_on() || !VarModule::has_var_module(boma.object()) {
        return;
    }
    if FOLLOWERS.contains(&boma.kind()) {
        // the followers' size, from their owner's Aura this frame. hitboxes go by the same scale
        {
            let object = boma.object();
            let now = PostureModule::base_scale(boma);
            let (base, size) = follow_size(
                now,
                VarModule::get_float(object, vars::common::instance::AURA_SIZE_BASE),
                VarModule::get_float(object, vars::common::instance::AURA_SIZE_SET),
                weapon_aura(boma)
            );
            if size != now {
                PostureModule::set_scale(boma, size, false);
            }
            VarModule::set_float(object, vars::common::instance::AURA_SIZE_BASE, base);
            VarModule::set_float(object, vars::common::instance::AURA_SIZE_SET, size);
        }
        return;
    }
    let scale_flag = *CONSTRAINT_FLAG_OFFSET_SCALE as u32;
    let is_grown = VarModule::is_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
    let Some(owner) = pinned_owner(boma) else {
        if is_grown {
            VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
            LinkModule::off_model_constraint_flag(boma, scale_flag);
        }
        VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
        return;
    };
    if VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED) {
        let size = PostureModule::base_scale(boma) / weapon_aura(boma);
        VarModule::off_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
        PostureModule::set_scale(boma, size, false);
    }
    // its Aura is its fighter's now, until it's let go
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, 0.0);

    let joint = LinkModule::get_model_constraint_target_joint(boma);
    if [hash40("top"), hash40("trans")].contains(&joint) {
        // pinned to the whole fighter, not held: Inkling's squid, Final Smash vehicles
        return;
    }
    // an article tells its fighter which bone it's on (HELD_JOINT), good for two frames, so the fighter's hitboxes know
    let mut free = None;
    for slot in 0..HELD_SLOTS {
        if VarModule::get_int(owner.object(), vars::common::instance::HELD_FRAME + slot) <= 0 {
            free = free.or(Some(slot));
        } else if VarModule::get_int64(owner.object(), vars::common::instance::HELD_JOINT + slot) == joint {
            free = Some(slot);
            break;
        }
    }
    if let Some(slot) = free {
        VarModule::set_int64(owner.object(), vars::common::instance::HELD_JOINT + slot, joint);
        VarModule::set_int(owner.object(), vars::common::instance::HELD_FRAME + slot, 2);
    }
    let flags = LinkModule::get_model_constraint_flag(boma) as u32;
    if flags & scale_flag != 0 && !is_grown {
        // the game scales this one itself
        return;
    }
    let mtx = *CONSTRAINT_FLAG_MTX as u32;
    let no_scale = *CONSTRAINT_FLAG_MTX_NO_SCALE as u32;
    let mut new_flags = flags | scale_flag;
    let mut size = [fighter_aura(owner); 3];
    if flags & mtx == 0 || VarModule::is_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX) {
        let place_and_rot = (*CONSTRAINT_FLAG_POSITION | *CONSTRAINT_FLAG_ORIENTATION) as u32;
        if flags & place_and_rot != place_and_rot || flags & *CONSTRAINT_FLAG_SET_MATRIX as u32 != 0 {
            return;
        }
        let own_joint = LinkModule::get_model_constraint_joint(boma);
        // with no motion, nothing resizes it
        // claude code: the size an article's own animation gives a bone this frame (0.01 hides a prop), from its pose: the game's joint_local_tra
        // (0x49c780) reads the same entry, where the size comes after the place and rotation. None if it has no motion
        let animated_size = 'animated_size: {
            const MOTION_MODULE: usize = 0x4f70900;
            const POSE_ENTRY: usize = 0x2c;
            const POSE_SIZE: usize = 0x1c;
            // one of an object's functions, by its place in the vtable
            unsafe fn method(object: usize, place: usize) -> usize {
                *((*(object as *const usize) + place) as *const usize)
            }
            let text = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize;
            let motion = *((boma as *mut BattleObjectModuleAccessor as usize + 0x88) as *const usize);
            if motion == 0 || *(motion as *const usize) != text + MOTION_MODULE || *((motion + 0x10) as *const usize) == 0 {
                break 'animated_size None;
            }
            // brings the pose up to date
            let mut place = Vector3f::zero();
            MotionModule::joint_local_tra(boma, Hash40::new_raw(own_joint), false, &mut place);

            let find_joint: extern "C" fn(usize, u64, u32) -> u32 = std::mem::transmute(method(motion, 0x648));
            let index = find_joint(motion, own_joint, 0) as usize;
            let skeleton = *((*((motion + 0x10) as *const usize) + 0x10) as *const usize);
            let get_pose: extern "C" fn(usize, u32) -> usize = std::mem::transmute(method(skeleton, 0x38));
            let pose = get_pose(skeleton, 0);
            let get_holder: extern "C" fn(usize) -> usize = std::mem::transmute(method(pose, 0x18));
            let buffer = **((get_holder(pose) + 8) as *const *const usize);
            let get_entries: extern "C" fn(usize) -> usize = std::mem::transmute(method(pose, 0x58));
            let entries = get_entries(pose);
            let finish: extern "C" fn(usize) = std::mem::transmute(method(buffer, 0x10));
            finish(buffer);
            Some(*((entries + index * POSE_ENTRY + POSE_SIZE) as *const [f32; 3]))
        };
        let animated = animated_size.unwrap_or([1.0; 3]);
        let own = PostureModule::scale(boma) * ModelModule::scale(boma);
        for (size, animated) in size.iter_mut().zip(animated) {
            *size *= own * animated;
        }
        new_flags |= mtx | no_scale;
        VarModule::on_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
    } else if flags & no_scale == 0 && model::body_model(owner).weapon_tree.contains(&joint) {
        // on a body weapon's bone, it takes that bone's size already
        size = [1.0; 3];
    }
    // setting the flags replaces them all
    LinkModule::set_model_constraint_flag(boma, new_flags);
    LinkModule::set_constraint_scale_offset(boma, &Vector3f::new(size[0], size[1], size[2]));
    VarModule::on_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
}

// a spot in the world, from a bone and an offset in its space
unsafe fn joint_spot(boma: &mut BattleObjectModuleAccessor, joint: u64, offset: [f32; 3]) -> [f32; 3] {
    // 16 bytes each, as the game reads and writes them (ext.rs joint_pos)
    let offset = [offset[0], offset[1], offset[2], 0.0];
    let mut pos = [0.0f32; 4];
    ModelModule::joint_global_position_with_offset(
        boma, Hash40::new_raw(joint), &*(offset.as_ptr() as *const Vector3f), &mut *(pos.as_mut_ptr() as *mut Vector3f), false
    );
    [pos[0], pos[1], pos[2]]
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// claude code: where one bone is in another bone's space, read from that bone's place and one unit each way. None if it's flattened
unsafe fn spot_from(boma: &mut BattleObjectModuleAccessor, joint: u64, bone: u64) -> Option<[f32; 3]> {
    let origin = joint_spot(boma, bone, [0.0; 3]);
    let away = minus(joint_spot(boma, joint, [0.0; 3]), origin);
    let mut spot = [0.0; 3];
    for i in 0..3 {
        let mut unit = [0.0; 3];
        unit[i] = 1.0;
        let way = minus(joint_spot(boma, bone, unit), origin);
        if dot(way, way) < 0.0001 {
            return None;
        }
        spot[i] = dot(away, way) / dot(way, way);
    }
    Some(spot)
}

// claude code: a point moves away from a center by the Aura share of how far it is past the arm
fn grow_out(point: [f32; 3], center: [f32; 3], arm: f32, aura: f32) -> [f32; 3] {
    let away = minus(point, center);
    let reach = dot(away, away).sqrt();
    if reach <= arm || reach < 0.0001 {
        return point;
    }
    let push = (reach - arm) * (aura - 1.0) / reach;
    [point[0] + away[0] * push, point[1] + away[1] * push, point[2] + away[2] * push]
}

// claude code: how a fighter's hitbox grows with their weapon: the (center, arm) for grow_out, in its bone's space.
// None if it isn't the weapon's
// - on the weapon's bone, or one an article is pinned to: from that bone
// - on the hand around the weapon (haver with sword1 in it): from the grip
// - anywhere else its bone can't say: most swings are on top, like kicks. so only one the game marks as a weapon's
//   (is_marked), out from the chest, past the arm that holds the weapon
unsafe fn weapon_growth(boma: &mut BattleObjectModuleAccessor, bone: u64, is_marked: bool) -> Option<([f32; 3], f32)> {
    let model = model::body_model(boma);
    let held = held_joints(boma);
    if model.weapon_tree.contains(&bone) || (held.contains(&bone) && bone != hash40("top")) {
        return Some(([0.0; 3], 0.0));
    }
    let weapons: Vec<u64> = held.iter().chain(model.weapons.iter()).copied().collect();
    if bone == hash40("haver") || bone == hash40("havel") {
        for weapon in weapons.iter() {
            if let Some(grip) = spot_from(boma, *weapon, bone) {
                if dot(grip, grip).sqrt() <= VarModule::get_float(boma.object(), vars::common::tuning::GRIP_REACH) {
                    return Some((grip, 0.0));
                }
            }
        }
    }
    if !is_marked {
        return None;
    }
    let grip = spot_from(boma, *weapons.first()?, bone)?;
    let chest = spot_from(boma, hash40("bust"), bone)?;
    let arm = minus(grip, chest);
    Some((chest, dot(arm, arm).sqrt()))
}

// grows one hitbox or grab box: its size, its place, and its far end if it's a capsule. size and points are where those
// sit in its script call's params
unsafe fn grow_box(params: &mut Vec<L2CValue>, size: usize, points: [usize; 2], growth: ([f32; 3], f32), aura: f32) {
    let (center, arm) = growth;
    let grown = params[size].get_f32() * aura;
    params[size] = L2CValue::new_num(grown);
    for first in points.iter().copied() {
        if (first..first + 3).any(|i| params[i].val_type == L2CValueType::Void) {
            continue;
        }
        let point = [params[first].get_f32(), params[first + 1].get_f32(), params[first + 2].get_f32()];
        for (i, value) in grow_out(point, center, arm, aura).iter().copied().enumerate() {
            params[first + i] = L2CValue::new_num(value);
        }
    }
}

// called as a hitbox comes out (hits.rs): the game leaves a bone's scale out of hitboxes, so a weapon's take its size
// here, the fighter's and a pinned article's own
pub unsafe fn weapon_hitbox(boma: &mut BattleObjectModuleAccessor, params: &mut Vec<L2CValue>) {
    if !is_aura_on() {
        return;
    }
    let (growth, aura) = if boma.is_fighter() {
        let region = params[35].get_i32();
        let is_weapon = [*ATTACK_REGION_SWORD, *ATTACK_REGION_HAMMER, *ATTACK_REGION_BAT, *ATTACK_REGION_PARASOL, *ATTACK_REGION_WHIP].contains(&region);
        // an object is only a weapon with an article out
        let is_object = region == *ATTACK_REGION_OBJECT && !held_joints(boma).is_empty();
        let bone = params[2].get_hash().hash;
        (weapon_growth(boma, bone, is_weapon || is_object), fighter_aura(boma))
    } else if let Some(owner) = pinned_owner(boma) {
        (Some(([0.0; 3], 0.0)), fighter_aura(owner))
    } else {
        return;
    };
    if let Some(growth) = growth {
        if aura != 1.0 {
            grow_box(params, 8, [9, 12], growth, aura);
        }
    }
}

// true if a fighter's grab boxes are a tether's: they have an article out. Pyra and Mythra always do, their sword
pub unsafe fn is_tether_grab(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_aura_on() && boma.is_fighter()
    && ![*FIGHTER_KIND_EFLAME, *FIGHTER_KIND_ELIGHT].contains(&boma.kind())
    && !held_joints(boma).is_empty()
}

// called as a tether's grab box comes out (hits.rs): it takes the tether's size
pub unsafe fn tether_grab(boma: &mut BattleObjectModuleAccessor, params: &mut Vec<L2CValue>) {
    let bone = params[1].get_hash().hash;
    let aura = fighter_aura(boma);
    if let Some(growth) = weapon_growth(boma, bone, true) {
        grow_box(params, 2, [3, 6], growth, aura);
    }
}

// the size of an effect that goes by Aura, like Lucario's hands
pub fn aura_effect_size(object: *mut BattleObject, aura: f32) -> f32 {
    let t = ((aura - VarModule::get_float(object, vars::common::tuning::MIN_SCALE_AURA)) / (VarModule::get_float(object, vars::common::tuning::MAX_SCALE_AURA) - VarModule::get_float(object, vars::common::tuning::MIN_SCALE_AURA))).clamp(0.0, 1.0);
    VarModule::get_float(object, vars::common::tuning::MIN_SCALE) + (VarModule::get_float(object, vars::common::tuning::MAX_SCALE) - VarModule::get_float(object, vars::common::tuning::MIN_SCALE)) * t
}

// a fighter starting a match: their model is looked up again, and they hold nothing
unsafe extern "C" fn aura_fighter_start(fighter: &mut L2CFighterCommon) {
    VarModule::set_int(fighter.battle_object, vars::common::instance::BODY_MODEL, 0);
    for slot in 0..HELD_SLOTS {
        VarModule::set_int(fighter.battle_object, vars::common::instance::HELD_FRAME + slot, 0);
    }
}

// every frame, every fighter (opff.rs): works out their Aura, keeps track of whether they're in a move,
// carries their moves farther, and keeps the aura effects up
pub unsafe extern "C" fn aura_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !is_aura_on() {
        return;
    }
    // every item's size and damage, by the Aura of the fighter who owns it (held, or the last to throw it), normal with
    // no owner. each fighter's frame runs this; a second time in the same frame changes nothing
    {
        if let Some(manager) = smash_rs::app::ItemManager::instance() {
            let mut sizes = Vec::new();
            for index in 0..manager.get_num_of_active_item_all() {
                let item = manager.get_active_item(index as u64) as *mut smash::app::Item;
                if item.is_null() {
                    continue;
                }
                let accessor = lua_bind::Item::item_module_accessor(item) as *mut ItemModuleAccessor;
                if accessor.is_null() {
                    continue;
                }
                let boma = &mut (*accessor).battle_object_module_accessor;
                let aura = active_fighter(lua_bind::Item::owner_id(item) as u32).map_or(1.0, |owner| fighter_aura(owner));
                // a power slot, not the ATTACK hook: items' scripts are Lua, and the game's Lua ATTACK doesn't go through the
                // function that hook replaces. the slot is Shulk's, so no item uses it, and knockback reads it too
                AttackModule::set_power_mul_5th(boma, aura);
                let id = boma.battle_object_id;
                let now = PostureModule::base_scale(boma);
                let (_, base, set) = ITEM_SIZES.iter().find(|size| size.0 == id).copied().unwrap_or((id, now, 0.0));
                let (base, size) = follow_size(now, base, set, aura);
                if size != now {
                    PostureModule::set_scale(boma, size, false);
                }
                sizes.push((id, base, size));
            }
            ITEM_SIZES = sizes;
        }
    }
    if !is_aura_fighter(boma) {
        return;
    }
    let aura = match fixed_aurapower(boma) {
        Some(aura) => aura,
        None => (percent_aura(boma.object(), DamageModule::damage(boma, 0)) * update_stock_aura(boma)).clamp(VarModule::get_float(fighter.battle_object, vars::common::tuning::BOTTOM), VarModule::get_float(fighter.battle_object, vars::common::tuning::CAP))
    };
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, aura);

    if boma.status() >= *FIGHTER_STATUS_KIND_SPECIAL_N
    && (0..8).any(|id| AttackModule::is_attack(boma, id, false)) {
        VarModule::on_flag(boma.object(), vars::common::status::AURA_STATUS_ATTACKED);
    }
    let in_move = is_in_move(boma);
    VarModule::set_flag(boma.object(), vars::common::instance::AURA_IN_MOVE, in_move);

    // carries a move farther: on top of its own movement, the rest of its Aura share is added from outside
    // (KineticModule::add_speed_outside, as HDR does), so code reading the move's own speeds sees vanilla's.
    // gravity counts only while rising, so a launch goes Aura times as high and falls as usual
    if aura != 1.0 && !StopModule::is_stop(boma) && is_in_move(boma) {
        let (motion_x, motion_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
        let (stop_x, stop_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
        let (_, gravity_y) = energy_speed(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        let x = motion_x + stop_x;
        let y = if boma.is_situation(*SITUATION_KIND_AIR) { motion_y + stop_y + gravity_y.max(0.0) } else { 0.0 };
        let push = Vector3f::new(x * (aura - 1.0), y * (aura - 1.0), 0.0);
        KineticModule::add_speed_outside(boma, *KINETIC_OUTSIDE_ENERGY_TYPE_WIND_NO_ADDITION, &push);
    }
    // hdr: a sword's size is its bone's scale, set every frame (sword_length, fighters/chrom/src/opff.rs and others)
    for joint in model::body_model(boma).weapons.iter() {
        ModelModule::set_joint_scale(boma, Hash40::new_raw(*joint), &Vector3f::new(aura, aura, aura));
    }
    // sizes every article of one fighter, and forgets the ones gone
    {
        let owner: &mut BattleObjectModuleAccessor = boma;
        let owner_id = owner.battle_object_id;
        let mut articles = Vec::new();
        for (id, was_active) in ARTICLES.iter().copied() {
            if !sv_battle_object::is_active(id) {
                if !was_active {
                    articles.push((id, false));
                }
                continue;
            }
            articles.push((id, true));
            let boma = &mut *sv_battle_object::module_accessor(id);
            if boma.get_int(*WEAPON_INSTANCE_WORK_ID_INT_ACTIVATE_FOUNDER_ID) as u32 == owner_id {
                size_article(boma);
            }
        }
        ARTICLES = articles;
    }
    for slot in 0..HELD_SLOTS {
        VarModule::countdown_int(boma.object(), vars::common::instance::HELD_FRAME + slot, 0);
    }
    // the aura on their hands, or the next part down BODY_CHAIN, always on while they're alive, sized by their Aura
    // like Lucario's
    let ids = [vars::common::instance::AURA_EFFECT_L, vars::common::instance::AURA_EFFECT_R];
    if is_out(boma) {
        for id in ids.iter().copied() {
            kill_kept(boma, id);
        }
        return;
    }
    let size = aura_effect_size(boma.object(), aura);
    let (joints, pos) = model::body_spot(boma, model::BODY_HANDS);
    for (id, joint) in ids.iter().copied().zip(joints).filter(|(_, joint)| *joint != 0) {
        let handle = keep_effect(boma, id, AURA_EFFECT, Hash40::new_raw(joint), &pos, &Vector3f::zero(), size);
        if handle != 0 {
            EffectModule::set_scale(boma, handle, &Vector3f::new(size, size, size));
        }
    }
}

// a weapon spawning: it has no Aura yet, and its size hasn't taken it. weapons are reused, so this clears
// what the last one left
unsafe extern "C" fn aura_weapon_start(weapon: &mut L2CWeaponCommon) {
    let boma = &mut *weapon.module_accessor;
    if !VarModule::has_var_module(boma.object()) {
        return;
    }
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED);
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_GROWN);
    VarModule::off_flag(boma.object(), vars::common::instance::AURA_ARTICLE_MTX);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_POWER, 0.0);
    VarModule::set_float(boma.object(), vars::common::instance::AURA_SIZE_SET, 0.0);
    let id = boma.battle_object_id;
    if is_aura_on() && !ARTICLES.iter().any(|article| article.0 == id) {
        ARTICLES.push((id, false));
    }
}

// claude code: aura mode, power a status sets on a hitbox after it's out (counters, charged
// projectiles) gets the Aura too
#[skyline::hook(replace = AttackModule::set_power)]
unsafe fn set_power_hook(boma: &mut BattleObjectModuleAccessor, id: i32, power: f32, arg4: bool) {
    let mul = power_mul(boma);
    original!()(boma, id, power * mul, arg4)
}

// claude code: aura mode, a projectile's size takes its Aura
#[skyline::hook(replace = PostureModule::set_scale)]
unsafe fn set_scale_hook(boma: &mut BattleObjectModuleAccessor, scale: f32, arg3: bool) {
    // what a scale a weapon sets gets multiplied by, once its size has taken its Aura
    let mul = if !(is_aura_on() && boma.is_weapon() && !FOLLOWERS.contains(&boma.kind()) && !NOT_PROJECTILES.contains(&boma.kind())
    && VarModule::has_var_module(boma.object())) || !VarModule::is_flag(boma.object(), vars::common::instance::AURA_WEAPON_SCALED) {
        1.0
    } else {
        weapon_aura(boma)
    };
    original!()(boma, scale * mul, arg3)
}

// a match loading: the last one's articles and items are gone, and their ids get used again
pub unsafe fn aura_match_start() {
    ARTICLES.clear();
    ITEM_SIZES.clear();
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(aura_fighter_start)
        .install();
    smashline::Agent::new("weapon")
        .on_start(aura_weapon_start)
        .on_line(Main, aura_article_frame)
        .install();
    skyline::install_hooks!(
        set_power_hook,
        set_scale_hook
    );
}
