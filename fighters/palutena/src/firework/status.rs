// Celestial Firework's firework statuses: the rise with its toss box, then the burst
use super::*;

const FLY: i32 = 0;
const EXPLODE: i32 = 1;

const BURST_LINKS: [i32; 2] = [6, 11];

// fly pre
unsafe extern "C" fn fly_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NONE, *GROUND_CORRECT_KIND_NONE as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

// fly main: start position, then the loop
unsafe extern "C" fn fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if let Some(owner) = config::fighter_of(boma) {
        let lr = PostureModule::lr(owner);
        PostureModule::set_lr(boma, lr);
        PostureModule::set_pos(boma, &Vector3f{x: PostureModule::pos_x(owner) + VarModule::get_float(weapon.battle_object, vars::palutena::tuning::OFFSET_X) * lr, y: PostureModule::pos_y(owner) + VarModule::get_float(weapon.battle_object, vars::palutena::tuning::OFFSET_Y), z: PostureModule::pos_z(owner)});
    }
    WorkModule::set_int(boma, VarModule::get_int(weapon.battle_object, vars::palutena::tuning::RISE_FRAMES), *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    // the toss box: angle 368 toward the burst spot, fkb as given
    macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 3.2, 368, 100, 105, 0, 3.6, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    // the toss carries a foe into the burst (wiki: "catch any fighters in its way and toss them up").
    // The firework keeps rising after a hit; the box is angle 368 and every frame its target is the burst spot
    // (RISE x frames left, straight up) reached when the rise ends. Sm4sh's 91 degrees and fkb 105 / 80 keep the
    // hitstun (fkb 105 ~ 49 frames in Divergence, over the 27-frame rise)
    let frames = VarModule::get_int(weapon.battle_object, vars::palutena::tuning::RISE_FRAMES).max(1);
    AttackModule::set_vec_target_pos(weapon.module_accessor, 0, Hash40::new("top"), &Vector2f { x: 0.0, y: VarModule::get_float(weapon.battle_object, vars::palutena::tuning::RISE) * frames as f32 }, frames as u32, false);
    macros::EFFECT_FOLLOW(weapon, Hash40::new("palutena_firework_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    weapon.fastshift(L2CValue::Ptr(fly_main_loop as *const () as _))
}

// fly main loop: rise, toss box, trail, then the burst
unsafe extern "C" fn fly_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    PostureModule::add_pos(boma, &Vector3f{x: 0.0, y: VarModule::get_float(weapon.battle_object, vars::palutena::tuning::RISE), z: 0.0});
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let life = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    if life <= 0 {
        weapon.change_status(EXPLODE.into(), false.into());
        return 0.into();
    }
    if VarModule::get_int(weapon.battle_object, vars::palutena::tuning::RISE_FRAMES) - life == VarModule::get_int(weapon.battle_object, vars::palutena::tuning::TOSS_LATE) {
        // the toss box: angle 368 toward the burst spot, fkb as given
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 3.2, 368, 100, 80, 0, 3.6, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    // the toss carries a foe into the burst (wiki: "catch any fighters in its way and toss them up").
    // The firework keeps rising after a hit; the box is angle 368 and every frame its target is the burst spot
    // (RISE x frames left, straight up) reached when the rise ends. Sm4sh's 91 degrees and fkb 105 / 80 keep the
    // hitstun (fkb 105 ~ 49 frames in Divergence, over the 27-frame rise)
    let frames = life.max(1);
    AttackModule::set_vec_target_pos(weapon.module_accessor, 0, Hash40::new("top"), &Vector2f { x: 0.0, y: VarModule::get_float(weapon.battle_object, vars::palutena::tuning::RISE) * frames as f32 }, frames as u32, false);
    // Villager's rising firework trail. A follow spawn moves its particles with the firework and
    // leaves nothing behind, so the bullet set (sparks + smoke) is spawned unfollowed every 3 frames at the
    // firework's spot and keeps emitting there, with the Lloid smoke every other spawn: a column of sparks and
    // smoke under the firework. All of it stops emitting at the burst and fades. The first spawn is on rise
    // frame 1, one RISE back down: the spot the firework and its toss box start from, so the column starts at
    // the launch. Alpha 0.5 / 0.4
    let frame = VarModule::get_int(weapon.battle_object, vars::palutena::tuning::RISE_FRAMES) - life;
    let first = frame == 1;
    if frame % VarModule::get_int(weapon.battle_object, vars::palutena::tuning::TRAIL_EVERY) == 0 || first {
        let y = if first { -VarModule::get_float(weapon.battle_object, vars::palutena::tuning::RISE) } else { 0.0 };
        macros::EFFECT(weapon, Hash40::new("palutena_firework_bullet"), Hash40::new("top"), 0, y, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        let trail_alpha = VarModule::get_float(weapon.battle_object, vars::palutena::tuning::TRAIL_ALPHA);
        macros::LAST_EFFECT_SET_ALPHA(weapon, trail_alpha);
        if first || frame % (VarModule::get_int(weapon.battle_object, vars::palutena::tuning::TRAIL_EVERY) * 2) == 0 {
            macros::EFFECT(weapon, Hash40::new("palutena_firework_trail"), Hash40::new("top"), 0, y - 2.0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
            let smoke_alpha = VarModule::get_float(weapon.battle_object, vars::palutena::tuning::SMOKE_ALPHA);
            macros::LAST_EFFECT_SET_ALPHA(weapon, smoke_alpha);
        }
    }
    0.into()
}

// fly end
unsafe extern "C" fn fly_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    AttackModule::clear_all(weapon.module_accessor);
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("palutena_firework_bullet"), false, false);
    EffectModule::kill_kind(weapon.module_accessor, Hash40::new("palutena_firework_trail"), false, false);
    0.into()
}

// explode pre
unsafe extern "C" fn explode_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NONE, *GROUND_CORRECT_KIND_NONE as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

// explode main: the 4-hit burst and its effects, then removal
unsafe extern "C" fn explode_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::set_int(boma, VarModule::get_int(weapon.battle_object, vars::palutena::tuning::BURST_FRAMES), *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    // the burst's first 3 hits hold the foe in the burst. Sm4sh's one box (kbg 240, bkb 50, rehit 5)
    // launches ~94 units after hit 1 (2.8 a frame up), out of the r10 box before hit 2. Hits 1-3 are links:
    // angle 368 pulled to the burst centre over 3 frames, fkb 40 (kb ~27 at weight 100 = ~14 frames of
    // Divergence hitstun, over the 5-frame gap). Hit 4 is Sm4sh's launcher as it was
    AttackModule::clear_all(weapon.module_accessor);
    macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 1.2, 368, 100, 40, 0, 10.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    AttackModule::set_vec_target_pos(weapon.module_accessor, 0, Hash40::new("top"), &Vector2f { x: 0.0, y: 0.0 }, 3, false);
    macros::EFFECT(weapon, Hash40::new("palutena_firework"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
    macros::EFFECT(weapon, Hash40::new("palutena_firework_spark"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
    macros::PLAY_SE(weapon, Hash40::new("se_palutena_special_l3_02"));
    weapon.fastshift(L2CValue::Ptr(explode_main_loop as *const () as _))
}

// frames count only outside hitlag, like Sm4sh's article frames, so a hit's freeze does not eat the gap
unsafe extern "C" fn explode_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let life = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let frame = VarModule::get_int(weapon.battle_object, vars::palutena::tuning::BURST_FRAMES) - life + 1;
    if BURST_LINKS.contains(&frame) {
        // the burst's first 3 hits hold the foe in the burst. Sm4sh's one box (kbg 240, bkb 50, rehit 5)
        // launches ~94 units after hit 1 (2.8 a frame up), out of the r10 box before hit 2. Hits 1-3 are links:
        // angle 368 pulled to the burst centre over 3 frames, fkb 40 (kb ~27 at weight 100 = ~14 frames of
        // Divergence hitstun, over the 5-frame gap). Hit 4 is Sm4sh's launcher as it was
        AttackModule::clear_all(weapon.module_accessor);
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 1.2, 368, 100, 40, 0, 10.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        AttackModule::set_vec_target_pos(weapon.module_accessor, 0, Hash40::new("top"), &Vector2f { x: 0.0, y: 0.0 }, 3, false);
    }
    if frame == VarModule::get_int(weapon.battle_object, vars::palutena::tuning::BURST_LAST) {
        // the burst's last hit: Sm4sh's launcher
        AttackModule::clear_all(weapon.module_accessor);
        macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 1.2, 80, 240, 0, 50, 10.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    if frame == VarModule::get_int(weapon.battle_object, vars::palutena::tuning::BURST_CLEAR) + 1 {
        AttackModule::clear_all(boma);
    }
    if life <= 0 {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
    0.into()
}

// explode end: nothing to clean up
unsafe extern "C" fn explode_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    AttackModule::clear_all(weapon.module_accessor);
    0.into()
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.status(Pre, FLY, fly_pre);
    agent.status(Main, FLY, fly_main);
    agent.status(End, FLY, fly_end);
    agent.status(Pre, EXPLODE, explode_pre);
    agent.status(Main, EXPLODE, explode_main);
    agent.status(End, EXPLODE, explode_end);
}
