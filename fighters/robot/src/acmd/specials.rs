use super::*;
use config::Special;
use smash::app::sv_animcmd::get_value_float;

unsafe extern "C" fn game_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
    }
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 25.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_SHOOT);
        ATTACK(agent, 0, 0, Hash40::new("head1"), 7.0, 361, 95, 0, 40, 7.0, 0.0, 7.0, 1.2, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_RETURN);
    }
}

unsafe extern "C" fn game_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 25.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_SHOOT);
        ATTACK(agent, 0, 0, Hash40::new("head1"), 4.0, 361, 95, 0, 30, 7.0, 0.0, 7.0, 1.2, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_RETURN);
    }
}

unsafe extern "C" fn effect_specialn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_wide"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.376, 0.502, 0.314);
    }
    frame(lua_state, 25.0);
    let param_float = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("miss_shoot_energy"));
    if WorkModule::get_float(boma, *FIGHTER_ROBOT_STATUS_BEAM_WORK_FLOAT_ENERGY_VALUE) < param_float {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_shot"), Hash40::new("head1"), 1.5, 3, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_miss"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 0.6, true);
        LAST_EFFECT_SET_RATE(agent, 1.25);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 1, 0.376, 0.502, 0.314);
    }
    frame(lua_state, 25.0);
    let param_float = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("miss_shoot_energy"));
    if WorkModule::get_float(boma, *FIGHTER_ROBOT_STATUS_BEAM_WORK_FLOAT_ENERGY_VALUE) < param_float {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_shot"), Hash40::new("head1"), 1.5, 3, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_miss"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_CONTROL);
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_SHOOT);
        ATTACK(agent, 0, 0, Hash40::new("head1"), 4.0, 361, 95, 0, 30, 7.0, 0.0, 7.0, 1.2, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BEAM_FLAG_NECK_RETURN);
    }
}

unsafe extern "C" fn effect_specialairn_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_wide"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.376, 0.502, 0.314);
    }
    frame(lua_state, 25.0);
    let param_float = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("miss_shoot_energy"));
    if WorkModule::get_float(boma, *FIGHTER_ROBOT_STATUS_BEAM_WORK_FLOAT_ENERGY_VALUE) < param_float {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_shot"), Hash40::new("head1"), 0, 2, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_miss"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairn_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 0.6, true);
        LAST_EFFECT_SET_RATE(agent, 1.25);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.376, 0.502, 0.314);
    }
    frame(lua_state, 25.0);
    let param_float = WorkModule::get_param_float(boma, hash40("param_special_n"), hash40("miss_shoot_energy"));
    if WorkModule::get_float(boma, *FIGHTER_ROBOT_STATUS_BEAM_WORK_FLOAT_ENERGY_VALUE) < param_float {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_shot"), Hash40::new("head1"), 0, 2, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_robobeam_miss"), Hash40::new("head1"), 1.5, 3.75, 1.63397e-06, -97.5, -90, 0, 1, true);
        }
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specials_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 4.5, 0.0, 13.0, 10.0, Some(0.0), Some(6.0), Some(10.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 4.0, 0.0, 13.0, -8.0, Some(0.0), Some(6.0), Some(-8.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 3.3, 0.0, 13.0, 12.0, Some(0.0), Some(6.0), Some(12.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 3.3, 0.0, 13.0, -8.0, Some(0.0), Some(6.0), Some(-8.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 64.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
}

unsafe extern "C" fn game_specials_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 90, 100, 5, 0, 9.5455, 0.0, 10.0, 12.0, Some(0.0), Some(10.0), Some(4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 120, 100, 0, 60, 8.4848, 0.0, 10.0, -12.0, Some(0.0), Some(10.0), Some(-4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 90, 100, 5, 0, 7.0, 0.0, 10.0, 12.0, Some(0.0), Some(10.0), Some(4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 120, 100, 0, 60, 7.0, 0.0, 10.0, -12.0, Some(0.0), Some(10.0), Some(-4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn game_specialairs_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 4.5, 0.0, 13.0, 10.0, Some(0.0), Some(6.0), Some(10.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 4.0, 0.0, 13.0, -8.0, Some(0.0), Some(6.0), Some(-8.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 3.3, 0.0, 13.0, 12.0, Some(0.0), Some(6.0), Some(12.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 3.0, 361, 92, 0, 70, 3.3, 0.0, 13.0, -8.0, Some(0.0), Some(6.0), Some(-8.0), 0.2857, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 60, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 64.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
}

unsafe extern "C" fn game_specialairs_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 90, 100, 5, 0, 9.5455, 0.0, 10.0, 12.0, Some(0.0), Some(10.0), Some(4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 120, 100, 0, 60, 8.4848, 0.0, 10.0, -12.0, Some(0.0), Some(10.0), Some(-4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 90, 100, 5, 0, 7.0, 0.0, 10.0, 12.0, Some(0.0), Some(10.0), Some(4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
        ATTACK(agent, 1, 0, Hash40::new("top"), 2.0, 120, 100, 0, 60, 7.0, 0.0, 10.0, -12.0, Some(0.0), Some(10.0), Some(-4.0), 0.2286, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_rush"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_BODY);
    }
}

unsafe extern "C" fn effect_specials_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
    }
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin"), Hash40::new("body"), 1, 0, 0, 0, 60, 90, 1, true);
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 0 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.1, 0.01, 0);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 1 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.22, 0.059, 0.039);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 2 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.176, 0.137, 0.059);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 3 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.235, 0.196, 0.255);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 4 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.157, 0.196);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 5 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.059, 0);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 6 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.098, 0.157);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 7 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.118, 0.039, 0.051);
            }
        }
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin_wind"), Hash40::new("body"), 1, 0, 0, 0, 60, 90, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin"), Hash40::new("body"), 1, 0, 0, 0, -100, -90, 1, true);
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 0 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.1, 0.01, 0);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 1 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.22, 0.059, 0.039);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 2 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.176, 0.137, 0.059);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 3 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.235, 0.196, 0.255);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 4 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.157, 0.196);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 5 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.059, 0);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 6 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.098, 0.157);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 7 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.118, 0.039, 0.051);
            }
        }
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin_wind"), Hash40::new("body"), 1, 0, 0, 0, -100, -90, 1, true);
        }
    }
    loop {
        if is_excute(agent) {
            LANDING_EFFECT_FLIP(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false, *EF_FLIP_YZ);
            EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3, 11, 14, 0, 0, 0, 0.7, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3, 11, -14, 0, 0, 0, 0.7, true);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn effect_specialairs_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin"), Hash40::new("body"), 1, 0, 0, 0, 60, 90, 1, true);
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 0 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.1, 0.01, 0);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 1 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.22, 0.059, 0.039);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 2 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.176, 0.137, 0.059);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 3 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.235, 0.196, 0.255);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 4 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.157, 0.196);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 5 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.059, 0);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 6 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.098, 0.157);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 7 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.118, 0.039, 0.051);
            }
        }
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin_wind"), Hash40::new("body"), 1, 0, 0, 0, 60, 90, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin"), Hash40::new("body"), 1, 0, 0, 0, -100, -90, 1, true);
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 0 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.1, 0.01, 0);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 1 {
            if WorkModule::is_flag(boma, *FIGHTER_ROBOT_INSTANCE_WORK_ID_FLAG_REGION_JP) {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
                }
            } else {
                if is_excute(agent) {
                    LAST_EFFECT_SET_COLOR(agent, 0.22, 0.059, 0.039);
                }
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 2 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.176, 0.137, 0.059);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 3 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.235, 0.196, 0.255);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 4 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.157, 0.196);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 5 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.059, 0);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 6 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.098, 0.098, 0.157);
            }
        }
        if WorkModule::get_int64(boma, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR) == 7 {
            if is_excute(agent) {
                LAST_EFFECT_SET_COLOR(agent, 0.118, 0.039, 0.051);
            }
        }
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("robot_armspin_wind"), Hash40::new("body"), 1, 0, 0, 0, -100, -90, 1, true);
        }
    }
    frame(lua_state, 2.0);
    loop {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3, 11, 14, 0, 0, 0, 0.7, true);
            EFFECT_FOLLOW(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3, 11, -14, 0, 0, 0, 0.7, true);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_specialsstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        fighters::robot::hooks::reflector_arm(boma);
    }
    FT_MOTION_RATE(agent, 0.4);
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 6.4);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 0.16);
}

unsafe extern "C" fn game_specialairsstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        fighters::robot::hooks::reflector_arm(boma);
    }
    FT_MOTION_RATE(agent, 0.4);
}

unsafe extern "C" fn game_specialairsstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 8.0);
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 6.4);
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 0.16);
}

unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 45, 100, 0, 80, 6.0, 0.0, 9.0, -4.5, Some(0.0), Some(10.0), Some(14.0), 1.0588, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 0.9167);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    FT_MOTION_RATE(agent, 0.7333);
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 0.9167);
}

unsafe extern "C" fn game_specialsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 135, 90, 0, 80, 9.8182, 0.0, 10.0, 12.0, Some(0.0), Some(15.0), Some(12.0), 0.5647, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 0.4583);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.9167);
}

unsafe extern "C" fn effect_specialsend_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("robot_armspin"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("robot_armspin_wind"), false, false);
        EFFECT(agent, Hash40::new("sys_hit_normal_s"), Hash40::new("top"), 0, 10, 20, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("sys_attack_arc_d"), Hash40::new("sys_attack_arc_d"), Hash40::new("top"), 0, 13, 6, 0, 40, 90, 1.1, true, *EF_FLIP_YZ);
        LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
        LAST_EFFECT_SET_RATE(agent, 2.0);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialairsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_ON, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 45, 100, 0, 80, 6.0, 0.0, 9.0, -4.5, Some(0.0), Some(10.0), Some(14.0), 1.0588, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 0.9167);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        shield!(agent, *MA_MSC_CMD_SHIELD_OFF, *COLLISION_KIND_REFLECTOR, *FIGHTER_ROBOT_REFLECTOR_KIND_ARMSPIN, *FIGHTER_REFLECTOR_GROUP_EXTEND);
    }
    FT_MOTION_RATE(agent, 0.7333);
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 0.9167);
}

unsafe extern "C" fn game_specialairsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 135, 90, 0, 80, 9.8182, 0.0, 10.0, 12.0, Some(0.0), Some(15.0), Some(12.0), 0.5647, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_PUNCH);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    FT_MOTION_RATE(agent, 0.4583);
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.9167);
}

unsafe extern "C" fn effect_specialairsend_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("robot_armspin"), false, false);
        EFFECT_OFF_KIND(agent, Hash40::new("robot_armspin_wind"), false, false);
        EFFECT(agent, Hash40::new("sys_hit_normal_s"), Hash40::new("top"), 0, 8, 20, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_FLIP(agent, Hash40::new("sys_attack_arc_d"), Hash40::new("sys_attack_arc_d"), Hash40::new("top"), 0, 13, 6, 0, 40, 90, 1.1, true, *EF_FLIP_YZ);
        LAST_EFFECT_SET_COLOR(agent, 0.196, 0.196, 0.216);
        LAST_EFFECT_SET_RATE(agent, 2.0);
    }
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BURNER_FLAG_TRANSFORM_COMP);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 260, 95, 0, 30, 7.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 260, 95, 0, 40, 7.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.75);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.5385, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.85);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.75);
    }
}

unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.75);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1538, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.85);
    }
}

unsafe extern "C" fn game_specialairhi_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_BURNER_FLAG_TRANSFORM_COMP);
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 260, 95, 0, 30, 7.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 260, 95, 0, 40, 7.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_start_hi"), Hash40::new("top"), 0, 0, 0, 0, 0, 180, 2.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.75);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_start"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.75);
    }
}

unsafe extern "C" fn effect_specialhirise_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_ring_blue"), Hash40::new("top"), 0, 0, 0, 0, 90, -90, 1.6, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("robot_roboburner"), Hash40::new("knee"), 0, 0, 0, 0, 90, -90, 1.6, false);
    }
}

unsafe extern "C" fn effect_specialhirise_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("robot_roboburner_ring"), Hash40::new("top"), 0, 0, 0, 0, 90, -90, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("robot_roboburner_violet"), Hash40::new("knee"), 0, 0, 0, 0, 90, -90, 1.2, false);
    }
    for _ in 0..6 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_equip_end"), Hash40::new("top"), 0, -3, 0, 0, 0, 0, 0.6, 2, 2, 2, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_GYRO_FLAG_SHOOT);
        ArticleModule::set_visibility_whole(boma, *FIGHTER_ROBOT_GENERATE_ARTICLE_GYRO, false, ArticleOperationTarget(0));
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 37.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3.26795e-06, 11, 13, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_slip_spark"), Hash40::new("top"), 0, 8.5, 9, 180, 0, 0, 1.5, true);
    }
}

unsafe extern "C" fn game_specialairlw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_GYRO_FLAG_SHOOT);
        ArticleModule::set_visibility_whole(boma, *FIGHTER_ROBOT_GENERATE_ARTICLE_GYRO, false, ArticleOperationTarget(0));
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 37.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialairlw_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), -3.26795e-06, 11, 13, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_slip_spark"), Hash40::new("top"), 0, 8.5, 9, 180, 0, 0, 1.5, true);
    }
}

unsafe extern "C" fn effect_speciallwhold_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8.5, 9, 0, 0, 0, 1.2, true);
        }
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -7, 0, 0, 0, 0, 0, 0.6, 7, 0, 7, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
    frame(lua_state, 40.0);
    for _ in 0..5 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8.5, 9, 0, 0, 0, 1.2, true);
        }
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 1, 15, 0, 15, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_speciallwhold_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    for _ in 0..4 {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -7, 0, 0, 0, 0, 0, 0.6, 7, 0, 7, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
    frame(lua_state, 40.0);
    for _ in 0..5 {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 1, 15, 0, 15, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialairlwhold_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8.5, 9, 0, 0, 0, 1.2, true);
        }
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -7, 0, 0, 0, 0, 0, 0.6, 7, 0, 7, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
    frame(lua_state, 40.0);
    for _ in 0..5 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8.5, 9, 0, 0, 0, 1.2, true);
        }
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 1, 15, 0, 15, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialairlwhold_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    for _ in 0..4 {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -7, 0, 0, 0, 0, 0, 0.6, 7, 0, 7, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.45, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 0.7, 3, 3, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
    frame(lua_state, 40.0);
    for _ in 0..5 {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 1, 15, 0, 15, 0, 0, 0, false);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 0, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT_FOLLOW_RND(agent, Hash40::new("robot_gyro_wind"), Hash40::new("top"), 0, 8, 9, 0, 180, 0, 0.6, 0, 1.5, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_COLOR(agent, 0.45, 0.35, 1);
            LAST_EFFECT_SET_ALPHA(agent, 0.6);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), -3.26795e-06, 10, 9, 0, 0, 0, 1.1, 5, 5, 5, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 2 => game_specialn_c2, 3 => game_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 2 => effect_specialn_c2, 3 => effect_specialn_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 3 => game_specialairn_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 2 => effect_specialairn_c2, 3 => effect_specialairn_c3);
    config::custom_acmd!(agent, Special::Side, "game_specials", 2 => game_specials_c2, 3 => game_specials_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specials", 2 => effect_specials_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialairs", 2 => game_specialairs_c2, 3 => game_specialairs_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairs", 2 => effect_specialairs_c2);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 2 => game_specialsstart_c2, 3 => game_specialsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 2 => game_specialairsstart_c2, 3 => game_specialairsstart_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 3 => effect_specialsend_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialairsend_c2, 3 => game_specialairsend_c3);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 3 => effect_specialairsend_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialairhi_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialairhi_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialhirise", 2 => effect_specialhirise_c2, 3 => effect_specialhirise_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_specialairlw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_specialairlw_c2);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhold", 2 => effect_speciallwhold_c2, 3 => effect_speciallwhold_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhold", 2 => effect_specialairlwhold_c2, 3 => effect_specialairlwhold_c3);
}
