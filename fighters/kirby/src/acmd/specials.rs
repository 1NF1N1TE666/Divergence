use super::*;
use config::Special;

unsafe fn push_speed(agent: &mut L2CAgentBase, x: f32, y: f32) {
    let x = x * PostureModule::lr(agent.module_accessor);
    if !KineticModule::is_enable_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_STOP) {
        sv_kinetic_energy!(reset_energy, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, *ENERGY_STOP_RESET_TYPE_AIR, 0.0, 0.0, 0.0, 0.0, 0.0);
        KineticModule::enable_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_STOP);
    }
    sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, x, y);
}

unsafe fn giant_hammer(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    WorkModule::set_float(boma, 1.5, *FIGHTER_KIRBY_STATUS_SPECIAL_S_WORK_FLOAT_HAMMER_SCALE);
    ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, false, -1);
    if !ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        return;
    }
    let article = ArticleModule::get_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER);
    let hammer = sv_battle_object::module_accessor(lua_bind::Article::get_battle_object_id(article) as u32);
    ModelModule::set_scale(hammer, 1.5);
}

unsafe extern "C" fn game_specialsstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.55);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, false, -1);
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_S_FLAG_NO_CHANGE);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.81818);
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        giant_hammer(agent);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 4.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.25);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 18.0, 70, 78, 0, 55, 3.5, 0.0, 4.5, 5.5, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 21.0, 70, 78, 0, 55, 5.4, 0.0, 4.5, 11.5, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 55.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 22.0, 48, 78, 0, 60, 6.3, 0.0, 4.5, 11.5, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 22.0, 48, 78, 0, 60, 3.0, 0.0, 4.5, 5.5, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.5);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 55.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.27, 75, 110, 50, 0, 5.4, 0.0, 4.3, 11.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.27, 75, 110, 50, 0, 3.2, 0.0, 4.3, 5.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 1.5);
        ATTACK(agent, 0, 0, Hash40::new("top"), 16.0, 70, 78, 0, 55, 3.2, 0.0, 4.3, 5.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 18.1, 70, 78, 0, 54, 5.4, 0.0, 4.3, 11.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 55.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 21.3, 50, 77, 0, 59, 6.5, 0.0, 4.3, 11.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 21.3, 50, 77, 0, 59, 3.2, 0.0, 4.3, 5.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.5);
    }
    frame(lua_state, 22.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 21.3, 50, 77, 0, 59, 6.5, 0.0, 4.3, 11.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 21.3, 50, 77, 0, 59, 3.2, 0.0, 4.3, 5.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 55.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specialsmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 40.0, 361, 78, 0, 60, 6.3, 0.0, 4.0, 16.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 40.0, 361, 78, 0, 60, 3.0, 0.0, 4.0, 8.0, None, None, None, 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.5);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 56.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 60.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specialairsmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 33.2, 50, 78, 0, 58, 6.2, 0.0, 4.0, 16.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HAMMER);
        ATTACK(agent, 1, 0, Hash40::new("top"), 33.2, 50, 78, 0, 58, 3.2, 0.0, 4.0, 8.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_HAMMER);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.5);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.66667);
    }
    frame(lua_state, 56.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, ArticleOperationTarget(0));
    }
    frame(lua_state, 60.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 1.0);
    }
}

unsafe extern "C" fn game_specialshold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialsjump_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
        ADD_SPEED_NO_LIMIT(agent, 0.0, -0.15);
    }
}

unsafe extern "C" fn game_specialsjumpsquat_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.4);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.71429);
    }
}

unsafe extern "C" fn game_specialsturn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.3);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_HAMMER, 0.76923);
    }
}

unsafe extern "C" fn effect_specialsstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_attack_arc"), Hash40::new("kirby_attack_arc"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true, *EF_FLIP_YZ);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("haver"), 7, 11, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT_FLIP(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false, *EF_FLIP_NONE);
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 10, 0, 0, 0, 180, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -20, 0, 1.1, false, *EF_FLIP_YZ);
    }
}

unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -30, 0, 1.1, false, *EF_FLIP_YZ);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 10, -3, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 7, 4, 13, -14, 0, 1.1, false, *EF_FLIP_YZ);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 10, -3, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specials_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.5, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT_FLIP(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false, *EF_FLIP_NONE);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_arc"), Hash40::new("kirby_onigoroshi_arc"), Hash40::new("top"), 1, 6, 3, -13, 4, 180, 1.4, false, *EF_FLIP_YZ);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -20, 0, 1.4, false, *EF_FLIP_YZ);
    }
}

unsafe extern "C" fn effect_specialairs_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.5, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_arc"), Hash40::new("kirby_onigoroshi_arc"), Hash40::new("top"), 1, 6, 3, -13, 4, 180, 1.4, false, *EF_FLIP_YZ);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -30, 0, 1.4, false, *EF_FLIP_YZ);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.4, true);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_arc"), Hash40::new("kirby_onigoroshi_arc"), Hash40::new("top"), 1, 7, 4, -13, 7, 190, 1.4, false, *EF_FLIP_YZ);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 7, 4, 13, -14, 0, 1.4, false, *EF_FLIP_YZ);
    }
}

unsafe extern "C" fn effect_specialsmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.7, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("haver"), -6, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.7, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_arc"), Hash40::new("kirby_onigoroshi_arc"), Hash40::new("top"), 1, 10, 3, 14, 55, -120, 1.55, false, *EF_FLIP_YZ);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -20, 0, 1.55, false, *EF_FLIP_YZ);
    }
}

unsafe extern "C" fn effect_specialairsmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.7, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("haver"), -6, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.7, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_arc"), Hash40::new("kirby_onigoroshi_arc"), Hash40::new("top"), 1, 10, 3, 14, 55, -120, 1.55, false, *EF_FLIP_YZ);
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("kirby_onigoroshi_wind"), Hash40::new("kirby_onigoroshi_wind"), Hash40::new("top"), 1, 6, 3, 13, -30, 0, 1.55, false, *EF_FLIP_YZ);
    }
}

unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("haver"), -0.01197, 11.9992, 0.13717, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    for _ in 0..2 {
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.7);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.45, true);
    }
}

unsafe extern "C" fn effect_specialsholdmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_counter_flash"), Hash40::new("haver"), 0, 15, 0, 0, 0, 0, 0.6, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -7, 0, 0, 0, 0, 0, 0.6, 10, 0, 6, 0, 0, 0, false);
        }
        wait(lua_state, 11.0);
    }
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, Hash40::new("special_hi"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 2.0);
    }
}

unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.2);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, false, -1);
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, Hash40::new("special_hi"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 5.0);
    }
}

unsafe extern "C" fn game_specialhi2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, Hash40::new("special_hi2"), false, -1.0);
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 0.33333);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        push_speed(agent, 0.0, 0.5);
    }
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 0.66667);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 13.0);
    for _ in 0..8 {
        if is_excute(agent) {
            KineticModule::clear_speed_all(boma);
        }
        wait(lua_state, 0.5);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        push_speed(agent, 0.0, -3.0);
    }
    FT_MOTION_RATE(agent, 0.7);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 1.42857);
    }
}

unsafe extern "C" fn game_specialhi2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, Hash40::new("special_hi2"), false, -1.0);
        push_speed(agent, 1.5, 0.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 0.5);
    }
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 60, 100, 0, 45, 8.0, 0.0, 5.0, 12.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 70, 100, 0, 45, 8.0, 0.0, 7.5, 12.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        push_speed(agent, 0.5, 0.3);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 80, 100, 0, 45, 8.0, 0.0, 7.5, 10.5, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 1.0);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_WORK_ID_FLAG_FINALCUTTER_CANCEL);
    }
}

unsafe extern "C" fn game_specialhi4_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 361, 100, 0, 70, 12.0, 0.0, 3.5, 7.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_NONE);
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, Hash40::new("special_hi4"), false, -1.0);
        ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTERSHOT, false, -1);
        QUAKE(agent, *CAMERA_QUAKE_KIND_L);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 0.83333);
    }
    frame(lua_state, 31.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_FINALCUTTER, 1.0);
    }
}

unsafe extern "C" fn effect_specialhi4_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        AFTER_IMAGE_OFF(agent, 0);
        LANDING_EFFECT(agent, Hash40::new("sys_quake"), Hash40::new("top"), 5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_soil_landing"), Hash40::new("top"), 5, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("kirby_star"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialhi2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3, 0, 90, 0, 0, 1.4, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.7, 1.0);
        effect!(agent, *MA_MSC_CMD_EFFECT_AFTER_IMAGE3_ON, Hash40::new("tex_kirby_cutter"), Hash40::new("tex_kirby_cutter"), 24, Hash40::new("haver"), 0, 3, 0.25, Hash40::new("haver"), 0, 26, 0.5, true, Hash40::new("null"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_BLEND_SRC_ONE, 1);
        EFFECT_FOLLOW(agent, Hash40::new("kirby_fcut_rise"), Hash40::new("haver"), 0, 3, 0.3, 0, 0, 0, 1, true);
    }
    frame(lua_state, 3.0);
    frame(lua_state, 5.0);
    frame(lua_state, 7.0);
    if is_excute(agent) {
        AFTER_IMAGE_OFF(agent, 3);
    }
    frame(lua_state, 8.0);
    frame(lua_state, 10.0);
    frame(lua_state, 13.0);
    frame(lua_state, 17.0);
    if is_excute(agent) {
        effect!(agent, *MA_MSC_CMD_EFFECT_AFTER_IMAGE3_ON, Hash40::new("tex_kirby_cutter"), Hash40::new("tex_kirby_cutter"), 12, Hash40::new("haver"), 0, 2.5, 0.5, Hash40::new("haver"), 0, 16, 0.3, true, Hash40::new("null"), Hash40::new("haver"), 0, 0, 0, 0, 0, 0, 1, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_BLEND_SRC_ONE, 1);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, -4, 16, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

// claude code: the meteor stone's jump off the ground, dying out before Kirby turns to stone
unsafe fn stone_hop(agent: &mut L2CAgentBase) {
    for i in 1..14 {
        frame(agent.lua_state_agent, i as f32);
        if is_excute(agent) && VarModule::is_flag(agent.battle_object, vars::kirby::status::STONE_HOP) {
            push_speed(agent, 0.0, 4.4 * (1.0 - i as f32 / 13.0));
        }
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw"), false, -1.0);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_WORK_ID_FLAG_STONE_BLINK_ONOFF);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_ground"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 25, 15, 0, 82, 8.0, 0.0, 4.0, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 25, 15, 0, 82, 8.0, 0.0, 4.0, -6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.76923);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw"), false, -1.0);
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
            StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
            GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            VarModule::on_flag(agent.battle_object, vars::kirby::status::STONE_HOP);
        }
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_WORK_ID_FLAG_STONE_BLINK_ONOFF);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 1.25);
    }
    stone_hop(agent);
    frame(lua_state, 14.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_ground"), false, -1.0);
    }
}

unsafe extern "C" fn game_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_air_lw"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 0.5);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 1.0);
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_WORK_ID_FLAG_STONE_BLINK_ONOFF);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_DAMAGE_POWER, 15);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_air"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 70, 87, 0, 53, 9.0, 0.0, 2.0, 0.0, None, None, None, 0.6, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 12.0, 70, 87, 0, 69, 9.0, 0.0, 2.0, 0.0, None, None, None, 0.6, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
        AttackModule::init_attack_pos(boma, 1);
    }
}

unsafe extern "C" fn game_specialairlw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.7931);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_air_lw"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 1.25);
    }
    stone_hop(agent);
    frame(lua_state, 14.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_WORK_ID_FLAG_STONE_BLINK_ONOFF);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_DAMAGE_POWER, 20);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.7931);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_air"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 270, 109, 0, 63, 6.3, 0.0, 2.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
    }
}

unsafe extern "C" fn game_speciallwtoair_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_air"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 70, 87, 0, 53, 9.0, 0.0, 2.0, 0.0, None, None, None, 0.6, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 12.0, 70, 87, 0, 69, 9.0, 0.0, 2.0, 0.0, None, None, None, 0.6, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
        AttackModule::init_attack_pos(boma, 1);
    }
}

unsafe extern "C" fn game_speciallwtoair_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_air"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 270, 109, 0, 63, 6.3, 0.0, 2.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
    }
    wait(lua_state, 12.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 270, 109, 0, 53, 6.3, 0.0, 2.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
    wait(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 270, 109, 0, 42, 6.3, 0.0, 2.0, 0.0, None, None, None, 0.7, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_speciallwtoground_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_ground"), false, -1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 25, 17, 0, 83, 8.0, 0.0, 4.0, 6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 6.0, 25, 17, 0, 83, 8.0, 0.0, 4.0, -6.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_BODY);
        AttackModule::init_attack_pos(boma, 0);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwtoground_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_lw_to_ground"), false, -1.0);
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairlw2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_air_lw2"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 2.0);
    }
}

unsafe extern "C" fn game_specialairlw2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.4);
    if is_excute(agent) {
        ArticleModule::change_motion(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, Hash40::new("special_air_lw2"), false, -1.0);
    }
    if is_excute(agent) && ArticleModule::is_exist(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE) {
        ArticleModule::set_rate(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STONE, 0.71429);
    }
}

unsafe extern "C" fn effect_speciallwtoground_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("kirby_star"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 0.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("kirby_stone_s_ground"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 0.706, 0.502, 0.392, 0.157);
    }
    wait(lua_state, 4.0);
    if is_excute(agent) {
        FLASH(agent, 0.314, 0.235, 0.157, 0.235);
    }
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH(agent, 0.706, 0.502, 0.392, 0.314);
    }
    wait(lua_state, 4.0);
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("kirby_stone_impact"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 33.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("kirby_star"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_speciallwtoair_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for _ in 0..5 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 12, 0, -90, 0, 0, 1.1, true);
        }
        wait(lua_state, 9.0);
    }
}

unsafe extern "C" fn effect_speciallwtoground_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("kirby_star"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 19.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.2, 60, 100, 10, 0, 3.5, 0.0, 6.5, 6.0, None, None, None, 0.7, 1.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.4, 60, 100, 10, 0, 4.0, 0.0, 6.5, 9.5, None, None, None, 0.7, 1.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 0, Hash40::new("top"), 6.0, 30, 50, 0, 40, 7.5, 0.0, 6.5, 15.0, None, None, None, 1.0, 1.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_NONE);
        ATTACK(agent, 3, 0, Hash40::new("top"), 2.4, 40, 100, 0, 10, 6.5, 0.0, 6.5, 5.5, None, None, None, 0.7, 1.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 4, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FREEZE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_specialnstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.75);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 0.6);
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 18.0);
    if is_excute(agent) {
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 2.8, 0.0);
        SET_SPEED_EX(agent, 2.8, 1.6, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_FLAG_INHALE);
        CATCH(agent, 0, Hash40::new("top"), 6.0, 0.0, 6.0, 5.0, None, None, None, *FIGHTER_STATUS_KIND_SWALLOWED, *COLLISION_SITUATION_MASK_GA);
        SEARCH(agent, 0, 0, Hash40::new("top"), 4.0, 0.0, 7.0, 8.0, None, None, None, *COLLISION_KIND_MASK_ATTACK, *HIT_STATUS_MASK_ALL, 0, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 5.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn game_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_FLAG_INHALE);
        CATCH(agent, 0, Hash40::new("top"), 6.5, 0.0, 6.0, 5.0, None, None, None, *FIGHTER_STATUS_KIND_SWALLOWED, *COLLISION_SITUATION_MASK_GA);
        SEARCH(agent, 0, 0, Hash40::new("top"), 3.0, 0.0, 7.0, 8.0, None, None, None, *COLLISION_KIND_MASK_ATTACK, *HIT_STATUS_MASK_ALL, 0, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 5.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        if boma.status_frame() < 4 && StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
            sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 2.8, 0.0);
            SET_SPEED_EX(agent, 2.8, 1.5, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        }
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        if boma.status_frame() < 9 && StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 1.6, 0.0);
        }
    }
}

unsafe extern "C" fn game_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.5);
}

unsafe extern "C" fn game_specialnswallow_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 5.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_FLAG_SWALLOW_COMP);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        if boma.status_frame() < 99 && StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_CONTROL, 1.3, 0.0);
        }
    }
}

unsafe extern "C" fn game_specialnspit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 5.0, 361, 0, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 4.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_FLAG_SPIT);
        ArticleModule::generate_article(boma, *FIGHTER_KIRBY_GENERATE_ARTICLE_STARMISSILE, false, -1);
        let target_task = WorkModule::get_int64(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_WORK_INT_TARGET_TASK);
        let target_hit_group = WorkModule::get_int64(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_WORK_INT_TARGET_HIT_GROUP);
        let target_hit_no = WorkModule::get_int64(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_WORK_INT_TARGET_HIT_NO);
        ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), target_task, target_hit_group, target_hit_no);
    }
}

unsafe extern "C" fn game_specialndrink_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, 8.0, 361, 0, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 4.0, 361, 100, 0, 0, 0.0, 1.0, *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_KIRBY_STATUS_SPECIAL_N_FLAG_SPIT);
    }
}

unsafe extern "C" fn effect_specialairnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("kirby_ice_breath"), Hash40::new("top"), 0, 6.5, 6, 0, 0, 0, 1, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("kirby_ice_breath"), Hash40::new("top"), 0, 6.5, 6, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("kirby_ice_breath"), Hash40::new("top"), 0, 6.5, 6, 0, 0, 0, 1, true);
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 10, 0, 4, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("kirby_ice_breath"), Hash40::new("top"), 0, 6.5, 6, 0, 0, 0, 1, true);
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 10, 0, 4, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5.5, -5, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.7, 1.0);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5.5, -5, 0, 180, 0, 1, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.7, 1.0);
    }
}

unsafe extern "C" fn effect_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 10, 0, 4, 0, 0, 0, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 10, 0, 4, 0, 0, 0, false);
    }
}

unsafe extern "C" fn expression_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
            ControlModule::set_rumble(boma, Hash40::new("rbkind_elecattack"), 0, true, 0x50000000);
        }
        smash::app::sv_animcmd::wait_loop_sync_mot(lua_state);
    }
}

unsafe extern "C" fn expression_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
            ControlModule::set_rumble(boma, Hash40::new("rbkind_elecattack"), 0, true, 0x50000000);
        }
        smash::app::sv_animcmd::wait_loop_sync_mot(lua_state);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 2 => game_specialsstart_c2, 3 => game_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 2 => game_specialsstart_c2, 3 => game_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialss", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairss", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsmax", 3 => game_specialsmax_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsmax", 3 => game_specialairsmax_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialshold", 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsholdstart", 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsholdmax", 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialswalk", 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsfall", 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsjump", 3 => game_specialsjump_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsjumpsquat", 3 => game_specialsjumpsquat_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialslanding", 3 => game_specialsjumpsquat_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialsturn", 3 => game_specialsturn_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 2 => effect_specialsstart_c2, 3 => effect_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsstart", 2 => effect_specialsstart_c2, 3 => effect_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialss", 2 => effect_specials_c2, 3 => effect_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairss", 2 => effect_specialairs_c2, 3 => effect_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsmax", 3 => effect_specialsmax_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsmax", 3 => effect_specialairsmax_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsholdmax", 3 => effect_specialsholdmax_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialhi2_c2, 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 2 => game_specialhi2_c2, 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi4", 2 => game_specialhi4_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi4", 2 => game_specialhi4_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi4", 2 => effect_specialhi4_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi4", 2 => effect_specialhi4_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 3 => effect_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 3 => effect_specialhi2_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_specialairlw_c2, 3 => game_specialairlw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwtoair", 2 => game_speciallwtoair_c2, 3 => game_speciallwtoair_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwtoground", 2 => game_speciallwtoground_c2, 3 => game_speciallwtoground_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw2", 2 => game_specialairlw2_c2, 3 => game_specialairlw2_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwtoground", 2 => effect_speciallwtoground_c2, 3 => effect_speciallwtoground_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwtoair", 3 => effect_speciallwtoair_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnstart", 2 => game_specialnstart_c2, 3 => game_specialnstart_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnloop", 2 => game_specialnloop_c2, 3 => game_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnloop", 2 => game_specialnloop_c2, 3 => game_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 3 => game_specialnend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnend", 3 => game_specialnend_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnswallow", 3 => game_specialnswallow_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnswallow", 3 => game_specialnswallow_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnspit", 3 => game_specialnspit_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnspit", 3 => game_specialnspit_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialndrink", 3 => game_specialndrink_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnloop", 2 => effect_specialairnloop_c2, 3 => effect_specialairnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnloop", 2 => effect_specialnloop_c2, 3 => effect_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "expression_specialnloop", 2 => expression_specialnloop_c2, 3 => expression_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "expression_specialairnloop", 2 => expression_specialnloop_c2, 3 => expression_specialnloop_c3);
}
