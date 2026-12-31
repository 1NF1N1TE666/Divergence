use super::*;
use config::Special;

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.6);
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_DIDDY_GENERATE_ARTICLE_GUN, false, -1);
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialncharge_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.3);
}

unsafe extern "C" fn game_specialndanger_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.23);
}

unsafe extern "C" fn game_specialncharge_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.38);
}

unsafe extern "C" fn effect_specialncharge_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -3.5, 0, -2, 0, 0, 0, 1, 6, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 9.0);
    }
}

unsafe extern "C" fn effect_specialndanger_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 10, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 18.0);
    }
}

unsafe extern "C" fn game_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.5, 30, 100, 0, 50, 6.0, 0.0, 8.0, 12.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 36.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnshoot_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FLIP(agent, Hash40::new("diddy_popgun"), Hash40::new("diddy_popgun"), Hash40::new("top"), 1, 9, 5, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true, *EF_FLIP_YZ);
        LAST_EFFECT_SET_RATE(agent, 1.3);
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FLIP(agent, Hash40::new("diddy_popgun"), Hash40::new("diddy_popgun"), Hash40::new("top"), 1, 9, 13, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true, *EF_FLIP_YZ);
        LAST_EFFECT_SET_RATE(agent, 1.3);
    }
}

unsafe extern "C" fn game_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, -0.5, 0.5);
        ArticleModule::generate_article(boma, *FIGHTER_DIDDY_GENERATE_ARTICLE_ITEM_PEANUTS, false, -1);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn effect_specialnshoot_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FLIP(agent, Hash40::new("diddy_popgun"), Hash40::new("diddy_popgun"), Hash40::new("top"), 1, 10.5, 5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true, *EF_FLIP_YZ);
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialnblow_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 25.0, 361, 65, 0, 45, 6.0, 0.0, 8.5, 11.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 18.0, 361, 60, 0, 40, 15.0, 0.0, 8.5, 11.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        SA_SET(agent, *SITUATION_KIND_AIR);
        SET_SPEED_EX(agent, -0.8, 2.3, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 69.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 80.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 96.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnblow_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("diddy_popgun_break_a"), Hash40::new("top"), -1.5, 8, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 8.5, 11, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("diddy_popgun_break_b"), Hash40::new("havel"), -1, -3, 5, -0.00002, 0.00002, 0, 2, true);
        FLASH(agent, 0, 0, 0, 1);
        COL_PRI(agent, 101);
    }
    wait(lua_state, 6.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 30, 0.118, 0, 0, 0.753);
    }
    wait(lua_state, 30.0);
    if is_excute(agent) {
        FLASH(agent, 0.118, 0, 0, 0.753);
    }
    wait(lua_state, 54.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 15, 0.502, 0, 0, 0);
    }
    wait(lua_state, 15.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialnblow_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 361, 87, 0, 30, 10.0, 0.0, 8.5, 7.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsjump_c2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.3);
}

unsafe extern "C" fn game_specialairsjump_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, -0.8);
        CATCH(agent, 0, Hash40::new("top"), 3.0, 0.0, 2.5, 4.5, None, None, None, *FIGHTER_STATUS_KIND_CLUNG_DIDDY, *COLLISION_SITUATION_MASK_G);
        CATCH(agent, 1, Hash40::new("top"), 4.0, 0.0, 5.5, 4.0, None, None, None, *FIGHTER_STATUS_KIND_CLUNG_DIDDY, *COLLISION_SITUATION_MASK_GA);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.5);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.0);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.0);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 1.0, 0.0);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR, 1);
        ADD_SPEED_NO_LIMIT(agent, 0.0, -1.5);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
    }
    frame(lua_state, 31.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairsjump_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4, 0, 0, 0, 90, 0.65, true, 1);
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 0, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 60, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.4);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 60, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.4);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
}

unsafe extern "C" fn effect_specialairsjump_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 4, 4, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    wait(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, 4, 0, 0, 0, 90, 0.65, true, 1);
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 0, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 60, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.4);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_ALPHA(agent, Hash40::new("sys_spin_wind"), Hash40::new("rot"), 0, 0, 0, 0, 60, 90, 0.5, 0, 0, 0, 0, 0, 0, true, 0.4);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
}

unsafe extern "C" fn game_specialairskick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    frame(lua_state, 3.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 3.0, 0.0);
        SET_SPEED_EX(agent, 3.0, -0.1, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("legl"), 17.0, 45, 65, 0, 80, 3.5, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("kneel"), 17.0, 40, 65, 0, 80, 4.0, 1.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("legl"), 12.0, 45, 55, 0, 80, 3.5, 0.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("kneel"), 12.0, 40, 55, 0, 80, 4.0, 1.0, 0.0, 0.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 8);
        ATK_POWER(agent, 1, 8);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 2.0, 0.0);
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairskick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 1.3, 1.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("legl"), 10.0, 361, 40, 0, 60, 3.5, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.3, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("kneel"), 8.0, 361, 40, 0, 60, 4.0, 1.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.3, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairskick_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP_ALPHA(agent, Hash40::new("sys_attack_speedline"), Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5.5, -10, 10, 0, 0, 1.2, true, *EF_FLIP_YZ, 1.5);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.7, 0.95);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("sys_attack_line"), Hash40::new("sys_attack_line"), Hash40::new("top"), 0, 6.5, -15, 10, 0, 0, 1.6, true, *EF_FLIP_YZ);
        LAST_EFFECT_SET_RATE(agent, 0.85);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 1, 2, 8, 0, 0, 0, 1.7, false);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP_ALPHA(agent, Hash40::new("diddy_mflip_kick_line"), Hash40::new("diddy_mflip_kick_line"), Hash40::new("top"), 0, 1.5, 15, 20, 0, 0, 1.4, true, *EF_FLIP_YZ, 1);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_line"), Hash40::new("top"), 0, 5, -13, 0, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn game_specialskicklanding_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 1.2, 0.0);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialslanding_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 20.0);
    if is_excute(agent) {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.5, 0.0);
    }
}

unsafe extern "C" fn game_specialsstickattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 1, 5.0, 361, 100, 0, 50, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 1, 3.0, 361, 50, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("handr"), 3.0, 361, 150, 0, 60, 6.0, 2.5, 2.0, 0.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        CHECK_FINISH_CAMERA(agent, 0, 0);
        AttackModule::set_catch_only_all(boma, true, false);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 361, 150, 0, 60, 3.0, 0.0, 1.5, -7.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, false, false, false, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
        AttackModule::set_catch_only_all(boma, true, false);
    }
}

unsafe extern "C" fn game_specialsstickattack2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 1, 5.0, 361, 100, 0, 50, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 1, 3.0, 361, 50, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        let target_task = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_TASK);
        let target_hit_group = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_HIT_GROUP);
        let target_hit_no = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_HIT_NO);
        ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target_task, target_hit_group, target_hit_no);
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        CORRECT(agent, *GROUND_CORRECT_KIND_AIR);
        SA_SET(agent, *SITUATION_KIND_AIR);
        WorkModule::enable_transition_term(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_S_TRANSITION_TERM_ID_GROUND);
        agent.clear_lua_stack();
        lua_args!(agent, -0.8, 2.5);
        smash::app::sv_animcmd::SET_SPEED(lua_state);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    }
}

unsafe extern "C" fn game_specialsstickjump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 1.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::on_flag(boma, *FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_GRAVITY_STABLE_UNABLE);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 2.0, 361, 50, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_STATUS_WORK_ID_FLAG_RESERVE_GRAVITY_STABLE_UNABLE);
        ATTACK(agent, 0, 0, Hash40::new("rot"), 7.5, 361, 40, 0, 30, 4.0, 0.0, -2.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.3, 0, false, false, false, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        AttackModule::set_catch_only_all(boma, true, false);
    }
}

unsafe extern "C" fn game_specialsstickjump2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 7.5, 270, 100, 0, 5, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 2.0, 361, 50, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
        CHECK_FINISH_CAMERA(agent, 5, -5);
        let target_task = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_TASK);
        let target_hit_group = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_HIT_GROUP);
        let target_hit_no = WorkModule::get_int64(boma, *FIGHTER_DIDDY_STATUS_MONKEY_FLIP_WORK_INT_TARGET_HIT_NO);
        ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target_task, target_hit_group, target_hit_no);
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        CORRECT(agent, *GROUND_CORRECT_KIND_AIR);
        SA_SET(agent, *SITUATION_KIND_AIR);
        WorkModule::enable_transition_term(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_S_TRANSITION_TERM_ID_GROUND);
        agent.clear_lua_stack();
        lua_args!(agent, 0.5, 3.6);
        smash::app::sv_animcmd::SET_SPEED(lua_state);
    }
}

unsafe extern "C" fn effect_specialsstickjump2_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_jump_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, false);
    }
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialhistart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairhistart_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialhistart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.9);
}

unsafe extern "C" fn game_specialairhistart_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0, 0.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
}

unsafe extern "C" fn game_specialairhidamage_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.1);
}

unsafe extern "C" fn game_specialairhijdamage_c3(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn game_specialairhijump_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_BOBY_ROLL_START);
        GroundModule::select_cliff_hangdata(boma, *FIGHTER_DIDDY_CLIFF_HANG_DATA_SPECIAL_HI as u32);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 85, 90, 0, 40, 6.4, 0.0, 5.0, -6.0, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("top"), 18.0, 85, 90, 0, 40, 6.4, 0.0, 5.0, 5.5, None, None, None, 2.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("waist"), 15.0, 75, 90, 0, 40, 4.5, -3.0, 0.0, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("waist"), 15.0, 75, 90, 0, 40, 4.5, -3.0, 0.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 30.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_BOBY_ROLL_START);
        WorkModule::on_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_ROLL_COMP_START);
        JostleModule::set_status(boma, true);
        GroundModule::select_cliff_hangdata(boma, *FIGHTER_CLIFF_HANG_DATA_DEFAULT as u32);
    }
}

unsafe extern "C" fn game_specialairhijump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        JostleModule::set_status(boma, false);
        WorkModule::on_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_BOBY_ROLL_START);
        GroundModule::select_cliff_hangdata(boma, *FIGHTER_DIDDY_CLIFF_HANG_DATA_SPECIAL_HI as u32);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("waist"), 7.0, 361, 75, 0, 40, 4.0, -3.0, 0.0, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("waist"), 7.0, 361, 75, 0, 40, 4.0, -3.0, 0.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("waist"), 7.0, 80, 80, 0, 40, 3.2, -3.0, 0.0, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("waist"), 7.0, 80, 80, 0, 40, 3.2, -3.0, 0.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 5.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("waist"), 5.0, 70, 80, 0, 40, 2.8, -3.0, 0.0, -5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
        ATTACK(agent, 1, 0, Hash40::new("waist"), 5.0, 70, 80, 0, 40, 2.8, -3.0, 0.0, 5.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_OBJECT);
    }
    wait(lua_state, 21.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_BOBY_ROLL_START);
        WorkModule::on_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_HI_FLAG_ROLL_COMP_START);
        JostleModule::set_status(boma, true);
        GroundModule::select_cliff_hangdata(boma, *FIGHTER_CLIFF_HANG_DATA_DEFAULT as u32);
    }
}

unsafe extern "C" fn effect_specialhicharge_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_charge_blue"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 0, -20, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_charge_blue"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 0, -20, 1, true);
    }
    let side = if PostureModule::lr(boma) < 0.0 { -90 } else { 90 };
    for step in 0..30 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing"), Hash40::new("top"), 0, 0, 0, 0, side, 0, 0.84 + 0.035 * step as f32, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialairhicharge_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_charge_hi_blue"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 0, -20, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_charge_hi_blue"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 0, -20, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, true);
    }
}

unsafe extern "C" fn effect_specialairhijump_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 90, -20, 1.7, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 90, -20, 1.7, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("diddy_bjet_blast_pink"), Hash40::new("top"), 0, 2, 0, 0, 90, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.3);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_smoke"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 0, -20, 0.9, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_smoke"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 0, -20, 0.9, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.84, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.875, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.91, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.945, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.98, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.015, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.05, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.085, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.12, true);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.155, true);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.19, true);
    }
    frame(lua_state, 34.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.225, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.26, true);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.295, true);
    }
    frame(lua_state, 43.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.33, true);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.365, true);
    }
    frame(lua_state, 49.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, true);
    }
    frame(lua_state, 52.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.435, true);
    }
    frame(lua_state, 55.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.47, true);
    }
    frame(lua_state, 58.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.505, true);
    }
    frame(lua_state, 61.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.54, true);
    }
    frame(lua_state, 64.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.575, true);
    }
    frame(lua_state, 67.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.61, true);
    }
    frame(lua_state, 70.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.645, true);
    }
    frame(lua_state, 73.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.68, true);
    }
    frame(lua_state, 76.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.715, true);
    }
    frame(lua_state, 79.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.75, true);
    }
    frame(lua_state, 82.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.785, true);
    }
    frame(lua_state, 85.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.82, true);
    }
    frame(lua_state, 88.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.855, true);
    }
}

unsafe extern "C" fn effect_specialairhijump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_blue"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 90, -20, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_blue"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 90, -20, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
        EFFECT(agent, Hash40::new("diddy_bjet_blast_blue"), Hash40::new("top"), 0, 2, 0, 0, 90, 0, 0.75, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.3);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_smoke"), Hash40::new("bust"), -2.5, -4.7, -4.5, 0, 0, -20, 0.9, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_smoke"), Hash40::new("bust"), -2.5, -4.7, 4.5, 0, 0, -20, 0.9, false);
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.84, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.875, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.91, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.945, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.98, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.015, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.05, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.085, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.12, true);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.155, true);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.19, true);
    }
    frame(lua_state, 34.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.225, true);
    }
    frame(lua_state, 37.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.26, true);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.295, true);
    }
    frame(lua_state, 43.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.33, true);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.365, true);
    }
    frame(lua_state, 49.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.4, true);
    }
    frame(lua_state, 52.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.435, true);
    }
    frame(lua_state, 55.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.47, true);
    }
    frame(lua_state, 58.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.505, true);
    }
    frame(lua_state, 61.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.54, true);
    }
    frame(lua_state, 64.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.575, true);
    }
    frame(lua_state, 67.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.61, true);
    }
    frame(lua_state, 70.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.645, true);
    }
    frame(lua_state, 73.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.68, true);
    }
    frame(lua_state, 76.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.715, true);
    }
    frame(lua_state, 79.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.75, true);
    }
    frame(lua_state, 82.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.785, true);
    }
    frame(lua_state, 85.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.82, true);
    }
    frame(lua_state, 88.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("diddy_bjet_landing_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.855, true);
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_DIDDY_GENERATE_ARTICLE_ITEM_BANANA, false, -1);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_DIDDY_STATUS_SPECIAL_LW_FLAG_ITEM_THROW);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        ArticleModule::shoot(boma, *FIGHTER_DIDDY_GENERATE_ARTICLE_ITEM_BANANA, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL), false);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FLIP(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -5, 3, -1, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 360, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_elec"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
}

unsafe extern "C" fn effect_specialairlw_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FLIP(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3, 3, -1, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 360, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_elec"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialncharge", 2 => game_specialncharge_c2, 3 => game_specialncharge_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairncharge", 2 => game_specialncharge_c2, 3 => game_specialncharge_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialndanger", 2 => game_specialndanger_c2, 3 => game_specialncharge_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairndanger", 2 => game_specialndanger_c2, 3 => game_specialncharge_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialncharge", 2 => effect_specialncharge_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairncharge", 2 => effect_specialncharge_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialndanger", 2 => effect_specialndanger_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairndanger", 2 => effect_specialndanger_c2);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnshoot", 2 => game_specialnshoot_c2, 3 => game_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnshoot", 2 => effect_specialnshoot_c2, 3 => effect_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnshoot", 2 => effect_specialnshoot_c2, 3 => effect_specialnshoot_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnblow", 2 => game_specialnblow_c2, 3 => game_specialnblow_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnblow", 2 => game_specialnblow_c2, 3 => game_specialnblow_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnblow", 2 => effect_specialnblow_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnblow", 2 => effect_specialnblow_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialsstart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsjump", 2 => game_specialairsjump_c2, 3 => game_specialairsjump_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsjump", 2 => effect_specialairsjump_c2, 3 => effect_specialairsjump_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairskick", 2 => game_specialairskick_c2, 3 => game_specialairskick_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairskick", 2 => effect_specialairskick_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialskicklanding", 2 => game_specialskicklanding_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialslanding", 2 => game_specialslanding_c2, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsstickattack", 3 => game_specialsstickattack_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstickattack2", 3 => game_specialsstickattack2_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstickjump", 3 => game_specialsstickjump_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstickjump2", 3 => game_specialsstickjump2_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstickjump2", 3 => effect_specialsstickjump2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhistart", 2 => game_specialhistart_c2, 3 => game_specialhistart_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhistart", 2 => game_specialairhistart_c2, 3 => game_specialairhistart_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhidamage", 3 => game_specialairhidamage_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhijdamage", 3 => game_specialairhijdamage_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Up, "game_specialairhijump", 2 => game_specialairhijump_c2, 3 => game_specialairhijump_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhicharge", 3 => effect_specialhicharge_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhicharge", 3 => effect_specialairhicharge_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhijump", 2 => effect_specialairhijump_c2, 3 => effect_specialairhijump_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_specialairlw_c2);
}
