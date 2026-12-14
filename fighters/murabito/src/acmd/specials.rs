// Villager's special move scripts: game, effect, sound and expression for each custom.

use super::*;
use config::Special;

// Neutral special, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_SEARCH);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_INT_TAKEOUT_REQUEST);
    }
}

// Neutral special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_SEARCH);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::inc_int(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_INT_TAKEOUT_REQUEST);
    }
}

// Neutral special, custom 3: effects.
unsafe extern "C" fn effect_specialn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_putaway_catch"), Hash40::new("top"), 0, 8, 23, 0, 0, 0, 1.6, true);
        LAST_EFFECT_SET_RATE(agent, 0.95);
    }
}

// Air neutral special, custom 3: effects.
unsafe extern "C" fn effect_specialairn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_putaway_catch"), Hash40::new("top"), 0, 8, 23, 0, 0, 0, 1.6, true);
    }
}

// Neutral special, custom 2: sounds.
unsafe extern "C" fn sound_specialn_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_c2_n01"));
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_n01"));
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_n02"));
    }
}

// Neutral special, custom 3: sounds.
unsafe extern "C" fn sound_specialn_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_c3_n05"));
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_n01"));
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_n02"));
    }
}

// Neutral special failure, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialnfailure_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 35, 8, 0, 90, 4.0, 0.0, 7.5, 10.0, Some(0.0), Some(7.5), Some(14.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_flower"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Neutral special failure, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialnfailure_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Neutral special failure, custom 2: effects.
unsafe extern "C" fn effect_specialnfailure_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_putaway_catch"), Hash40::new("top"), 0, 8, 12, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.157, 0.902);
        LAST_EFFECT_SET_RATE(agent, -1.0);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_leaf1"), Hash40::new("top"), 0, 7.5, 12, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("murabito_putaway_catch"), true, true);
    }
}

// Neutral special fire, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialnfire_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.8);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
    FT_MOTION_RATE(agent, 1.0);
}

// Neutral special pickup, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialntake_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
}

// Neutral special use, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialnuse_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_N_FLAG_TAKEOUT);
    }
}

// Side special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.88);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_S_FLAG_CLAYROCKET);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 2.64);
    frame(lua_state, 22.0);
    FT_MOTION_RATE(agent, 0.88);
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_S_FLAG_FALL);
    }
}

// Up special, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_HI_FLAG_START);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 40, 0, 100, 7.5, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

// Air up special end, custom 3: hitboxes and timing.
unsafe extern "C" fn game_specialairhiend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 40, 0, 100, 7.5, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 0.3);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 60, 40, 0, 100, 6.0, 0.0, 11.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Up special, custom 3: effects.
unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
}

// Up special, custom 3: sounds.
unsafe extern "C" fn sound_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_c3_h05"));
    }
}

// Air up special, custom 3: sounds.
unsafe extern "C" fn sound_specialairhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_c3_h05"));
    }
}

// Air up special landing, custom 2: hitboxes and timing.
unsafe extern "C" fn game_specialairhilanding_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special part 1, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw1_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.529);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_LW_PLANT_FLAG_CHECK_PLANT);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MURABITO_GENERATE_ARTICLE_SEED, false, -1);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_LW_PLANT_FLAG_PLANT);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 0.881);
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 0.705);
}

// Down special part 1, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallw1_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.881);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_LW_PLANT_FLAG_CHECK_PLANT);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_MURABITO_GENERATE_ARTICLE_SEED, false, -1);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_STATUS_SPECIAL_LW_PLANT_FLAG_PLANT);
    }
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 1.058);
    frame(lua_state, 29.0);
    FT_MOTION_RATE(agent, 0.793);
    frame(lua_state, 49.0);
    FT_MOTION_RATE(agent, 0.881);
}

// Down special part 1, custom 2: sounds.
unsafe extern "C" fn sound_speciallw1_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_l01"));
    }
    wait(lua_state, 43.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_murabito_special_c2_l06"));
    }
}

// Down special part 1 failure, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw1failure_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ArticleModule::generate_article_enable(boma, *FIGHTER_MURABITO_GENERATE_ARTICLE_SEED, false, -1);
    }
    frame(lua_state, 55.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_MURABITO_GENERATE_ARTICLE_SEED, ArticleOperationTarget(0));
    }
}

// Down special part 2, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLAG_WATER);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLAG_WATER);
    }
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 0.8);
}

// Down special part 2, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallw2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLAG_WATER);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_MURABITO_INSTANCE_WORK_ID_FLAG_WATER);
    }
}

// Down special part 1, custom 2: effects.
unsafe extern "C" fn effect_speciallw1_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 10, 0, 0, 0, 0.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("murabito_seed_soil"), Hash40::new("top"), 0, 0, 10, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("murabito_clay"), Hash40::new("top"), 0, 0, 10, 0, 0, 0, 0.45, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 56.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 4, 10, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
}

// Air down special part 2, custom 2: effects.
unsafe extern "C" fn effect_specialairlw2_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_water"), Hash40::new("top"), 0, 2, 7, 0, 0, 0, 1, true);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("murabito_water"), false, false);
    }
}

// Down special part 2, custom 3: effects.
unsafe extern "C" fn effect_speciallw2_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("murabito_water"), Hash40::new("top"), 0, 2, 9, 340, 0, 0, 1.6, true);
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("murabito_water"), false, false);
    }
}

// Down special part 2, custom 3: sounds.
unsafe extern "C" fn sound_speciallw2_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_murabito_special_c3_l02"));
    }
}

// the axe's two hitboxes
unsafe fn axe(agent: &mut L2CAgentBase, ids: [u64; 2], damage: f32, angle: u64, kbg: i32, bkb: i32, hitlag: f32) {
    let parts: [(&str, f32, f32, f32, f32); 2] = if ids[0] == 0 {
        [("haver", 5.0, 0.0, 6.5, 0.0), ("haver", 3.0, 0.0, 1.0, 0.0)]
    } else {
        [("top", 5.0, 0.0, 5.5, 11.5), ("top", 3.0, 0.0, 6.0, 5.5)]
    };
    for (id, (bone, size, x, y, z)) in ids.iter().zip(parts.iter()) {
        ATTACK(agent, *id, 0, Hash40::new(bone), damage, angle, kbg, 0, bkb, *size, *x, *y, *z, None, None, None, hitlag, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 9, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_OBJECT);
    }
}

// Down special part 3, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw3_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        axe(agent, [0, 1], 6.0, 361, 100, 36, 1.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        axe(agent, [2, 3], 6.0, 361, 100, 36, 1.0);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 31.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special part 3, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallw3_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        axe(agent, [0, 1], 16.0, 60, 40, 120, 1.4);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        axe(agent, [2, 3], 16.0, 60, 40, 120, 1.4);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special part 3 hit, custom 2: hitboxes and timing.
unsafe extern "C" fn game_speciallw3hit_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 0.8);
}

// Down special part 3 hit, custom 3: hitboxes and timing.
unsafe extern "C" fn game_speciallw3hit_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 34.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Down special part 3 hit, custom 3: sounds.
unsafe extern "C" fn sound_speciallw3hit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_common_sword_swing_m"));
        PLAY_SE(agent, Hash40::new("se_murabito_special_l04"));
        SoundModule::set_se_pitch_cent(boma, Hash40::new("se_murabito_special_l04"), -300.0);
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 3 => effect_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 3 => effect_specialairn_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialn", 2 => sound_specialn_c2, 3 => sound_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairn", 2 => sound_specialn_c2, 3 => sound_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfailure", 2 => game_specialnfailure_c2, 3 => game_specialnfailure_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfailure", 2 => game_specialnfailure_c2, 3 => game_specialnfailure_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnfailure", 2 => effect_specialnfailure_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnfailure", 2 => effect_specialnfailure_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnfire", 3 => game_specialnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnfire", 3 => game_specialnfire_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialntake", 3 => game_specialntake_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairntake", 3 => game_specialntake_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnuse", 3 => game_specialnuse_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnuse", 3 => game_specialnuse_c3);

    config::custom_acmd!(agent, Special::Side, "game_specials", 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 3 => game_specials_c3);

    config::custom_acmd!(agent, Special::Up, "game_specialhi", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhiend", 3 => game_specialairhiend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 3 => effect_specialhi_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 3 => sound_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhilanding1", 2 => game_specialairhilanding_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhilanding2", 2 => game_specialairhilanding_c2, _ => acmd_stub);

    config::custom_acmd!(agent, Special::Down, "game_speciallw1", 2 => game_speciallw1_c2, 3 => game_speciallw1_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw1", 2 => sound_speciallw1_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw1", 2 => effect_speciallw1_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallw1failure", 2 => game_speciallw1failure_c2, 3 => game_speciallw1failure_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw1failure", 2 => game_speciallw1failure_c2, 3 => game_speciallw1failure_c2);
    config::custom_acmd!(agent, Special::Down, "game_speciallw2", 2 => game_speciallw2_c2, 3 => game_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw2", 2 => game_speciallw2_c2, 3 => game_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw2", 2 => effect_specialairlw2_c2, 3 => effect_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw2", 3 => effect_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw2", 3 => sound_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw2", 3 => sound_speciallw2_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw3", 2 => game_speciallw3_c2, 3 => game_speciallw3_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw3", 2 => game_speciallw3_c2, 3 => game_speciallw3_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw3hit", 2 => game_speciallw3hit_c2, 3 => game_speciallw3hit_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw3hit", 2 => game_speciallw3hit_c2, 3 => game_speciallw3hit_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw3hit", 3 => sound_speciallw3hit_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw3hit", 3 => sound_speciallw3hit_c3);
}
