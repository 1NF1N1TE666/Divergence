// Villager's tree: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// hitbox of the growing tree
unsafe fn grow_box(agent: &mut L2CAgentBase, first: bool, damage: f32, size: f32) {
    if first {
        ATTACK(agent, 0, 0, Hash40::new("tree"), damage, 80, 100, 0, 30, size, 0.0, 12.0, 0.0, Some(0.0), Some(5.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
    } else {
        ATTACK(agent, 0, 0, Hash40::new("tree"), damage, 80, 100, 0, 30, size, 0.0, 11.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
    }
}

// hitbox of the falling tree
unsafe fn fall_box(agent: &mut L2CAgentBase, id: u64, damage: f32, kbg: i32, bkb: i32, size: f32, y: f32, z: f32, hitlag: f32) {
    ATTACK(agent, id, 0, Hash40::new("tree"), damage, 60, kbg, 0, bkb, size, 0.0, y, z, None, None, None, hitlag, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
}

// Appear, custom 2: hitboxes and timing.
unsafe extern "C" fn game_appear_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 13.0);
    if is_excute(agent) {
        grow_box(agent, true, 12.0, 6.5);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        grow_box(agent, false, 10.0, 8.5);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Appear, custom 3: hitboxes and timing.
unsafe extern "C" fn game_appear_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.6);
    frame(lua_state, 1.0);
    MotionModule::set_rate(agent.module_accessor, 0.2);
    frame(lua_state, 3.0);
    MotionModule::set_rate(agent.module_accessor, 1.0);
    frame(lua_state, 13.0);
    if is_excute(agent) {
        grow_box(agent, true, 20.0, 7.0);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        grow_box(agent, false, 16.0, 9.0);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Appear, custom 3: sounds.
unsafe extern "C" fn sound_appear_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_l03"));
    }
}

// Damaged, custom 2: hitboxes and timing.
unsafe extern "C" fn game_damage_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("tree"), 5.0, 30, 110, 0, 40, 13.0, 0.0, 12.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 20, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Fallen, custom 2: hitboxes and timing.
unsafe extern "C" fn game_fallen_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 14.0);
    if is_excute(agent) {
        fall_box(agent, 0, 12.0, 100, 30, 7.0, 17.5, 0.0, 1.0);
        fall_box(agent, 1, 12.0, 100, 30, 5.5, 10.0, 5.5, 1.0);
        fall_box(agent, 2, 12.0, 100, 30, 5.5, 10.0, -5.5, 1.0);
    }
}

// Fallen, custom 3: hitboxes and timing.
unsafe extern "C" fn game_fallen_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.6);
    MotionModule::set_rate(agent.module_accessor, 0.5);
    frame(lua_state, 8.0);
    MotionModule::set_rate(agent.module_accessor, 0.8333);
    frame(lua_state, 14.0);
    if is_excute(agent) {
        fall_box(agent, 0, 27.0, 90, 50, 6.8, 16.5, 0.0, 2.0);
        fall_box(agent, 1, 27.0, 90, 50, 5.343, 10.0, 5.5, 2.0);
        fall_box(agent, 2, 27.0, 90, 50, 5.343, 10.0, -5.5, 2.0);
    }
    frame(lua_state, 20.0);
    MotionModule::set_rate(agent.module_accessor, 1.25);
    frame(lua_state, 30.0);
    MotionModule::set_rate(agent.module_accessor, 1.0);
}

// Damaged, custom 2: effects. The counter swing bursts a cloud off the leaves.
unsafe extern "C" fn effect_damage_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_leaf1"), Hash40::new("top"), 0, 12, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("tree"), 0, 11, 5, 0, 0, 0, 2.9, 0, 0, 0, 0, 0, 0, false, 0.6);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_tree_smoke"), Hash40::new("tree"), 0, 12, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
}

// Fallen, custom 2: effects.
unsafe extern "C" fn effect_fallen_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
    frame(lua_state, 19.0);
    loop {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("murabito_leaf2"), Hash40::new("tree"), 0, 10, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 8.0);
    }
}

// Fallen, custom 3: sounds.
unsafe extern "C" fn sound_fallen_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_l07"));
        SoundModule::set_se_pitch_cent(boma, Hash40::new("se_murabito_special_l07"), -1000.0);
    }
}

// Bound, custom 2: hitboxes and timing.
unsafe extern "C" fn game_bound_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATK_POWER(agent, 0, 8);
        ATK_POWER(agent, 1, 8);
    }
}

// Bound, custom 3: hitboxes and timing.
unsafe extern "C" fn game_bound_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    set_scale(agent, 1.6);
    MotionModule::set_rate(agent.module_accessor, 0.8333);
    frame(lua_state, 2.0);
    if is_excute(agent) {
        KineticModule::add_speed(boma, &Vector3f { x: 0.0, y: 1.0, z: 0.0 });
        AttackModule::clear(boma, 2, false);
        ATTACK(agent, 0, 0, Hash40::new("tree"), 18.0, 60, 100, 0, 40, 7.0, 0.0, 16.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("tree"), 18.0, 60, 100, 0, 40, 7.0, 0.0, 10.0, 3.0, Some(0.0), Some(10.0), Some(-3.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 6, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
    }
}

// Bound, custom 3: effects.
unsafe extern "C" fn effect_bound_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_erase_smoke2"), Hash40::new("tree"), 0, 10, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

// Bound, custom 3: sounds.
unsafe extern "C" fn sound_bound_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::get_int64(boma, *WEAPON_MURABITO_TREE_STATUS_FALLEN_WORK_INT_HIT_NUM) == 1 {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_murabito_special_l08"));
            SoundModule::set_se_pitch_cent(boma, Hash40::new("se_murabito_special_l08"), -500.0);
        }
    } else {
        if is_excute(agent) {
            PLAY_SE(agent, Hash40::new("se_murabito_special_l09"));
            SET_PLAY_INHIVIT(agent, Hash40::new("se_murabito_special_l09"), 60);
        }
    }
}

// Broken by damage, custom 3: effects.
unsafe extern "C" fn effect_damagedestruct_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 30.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_erase_smoke2"), Hash40::new("top"), 0, 7.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.588);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
}

// Disappear, custom 3: effects.
unsafe extern "C" fn effect_disappear_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 82.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("murabito_erase_smoke2"), Hash40::new("top"), 0, 7.5, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
}

// Broken after falling, custom 2: effects.
unsafe extern "C" fn effect_fallendestruct_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let rot = |boma| [
        WorkModule::get_float(boma, *WEAPON_MURABITO_TREE_INSTANCE_WORK_ID_FLOAT_SMOKE_ROT_X),
        WorkModule::get_float(boma, *WEAPON_MURABITO_TREE_INSTANCE_WORK_ID_FLOAT_SMOKE_ROT_Y),
        WorkModule::get_float(boma, *WEAPON_MURABITO_TREE_INSTANCE_WORK_ID_FLOAT_SMOKE_ROT_Z),
    ];
    if is_excute(agent) {
        let r = rot(boma);
        EFFECT(agent, Hash40::new("murabito_tree_smoke"), Hash40::new("tree"), 0, 13, 0, r[0], r[1], r[2], 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("murabito_leaf1"), Hash40::new("tree"), 0, 13, 0, r[0], r[1], r[2], 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        let r = rot(boma);
        EFFECT(agent, Hash40::new("murabito_erase_smoke2"), Hash40::new("tree"), 0, 12, 0, r[0], r[1], r[2], 1.4, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 14, 1, 1, 1, 0.588);
    }
    wait(lua_state, 14.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
}

// Destroyed, custom 3: hitboxes and timing.
unsafe extern "C" fn game_dead_c3(agent: &mut L2CAgentBase) {
    set_scale(agent, 1.6);
    config::vanilla_acmd(agent, "game_dead");
}

// Scale, custom 3: hitboxes and timing.
unsafe extern "C" fn game_scale_c3(agent: &mut L2CAgentBase) {
    set_scale(agent, 1.6);
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_appear", 2 => game_appear_c2, 3 => game_appear_c3);
    config::custom_acmd!(agent, Special::Down, "sound_appear", 3 => sound_appear_c3);
    config::custom_acmd!(agent, Special::Down, "game_damage", 2 => game_damage_c2, 3 => game_scale_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_fallen", 2 => game_fallen_c2, 3 => game_fallen_c3);
    config::custom_acmd!(agent, Special::Down, "effect_damage", 2 => effect_damage_c2);
    config::custom_acmd!(agent, Special::Down, "effect_fallen", 2 => effect_fallen_c2);
    config::custom_acmd!(agent, Special::Down, "sound_fallen", 3 => sound_fallen_c3);
    config::custom_acmd!(agent, Special::Down, "game_bound", 2 => game_bound_c2, 3 => game_bound_c3);
    config::custom_acmd!(agent, Special::Down, "effect_bound", 3 => effect_bound_c3);
    config::custom_acmd!(agent, Special::Down, "sound_bound", 3 => sound_bound_c3);
    config::custom_acmd!(agent, Special::Down, "game_dead", 3 => game_dead_c3);
    config::custom_acmd!(agent, Special::Down, "game_disappear", 3 => game_scale_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_disappear", 3 => effect_disappear_c3);
    config::custom_acmd!(agent, Special::Down, "game_damagedestruct", 3 => game_scale_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_damagedestruct", 3 => effect_damagedestruct_c3);
    config::custom_acmd!(agent, Special::Down, "game_fallendestruct", 3 => game_scale_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "effect_fallendestruct", 2 => effect_fallendestruct_c2);
}
