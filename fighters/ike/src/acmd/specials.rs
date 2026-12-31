use super::*;
use config::Special;

unsafe fn leap_angle(agent: &mut L2CAgentBase, angle: f32) {
    let energy = KineticModule::get_energy(agent.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
    lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, angle, 1);
}

unsafe fn tempest_ring(agent: &mut L2CAgentBase, y: f32, z: f32, lean: f32, scale: f32) {
    let open = 14.0 * PostureModule::lr(agent.module_accessor);
    EFFECT(agent, Hash40::new("sys_spin_wind"), Hash40::new("top"), 0, y, z, lean, 0, open, scale, 0, 0, 0, 0, 0, 0, true);
}

unsafe fn speed_lines(agent: &mut L2CAgentBase, scale: f32) {
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 3, -2, 0, 180, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -5, 0, 180, 0, scale * 1.2, true);
    LAST_EFFECT_SET_COLOR(agent, 0.75, 0.88, 1.0);
    EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 13, -2, 0, 180, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 0.3, 0.55, 1.0);
}

unsafe fn gold_aura(agent: &mut L2CAgentBase, z: f32, scale: f32) {
    EFFECT_FOLLOW(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, z, 0, 0, 0, scale, true);
    LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
}

unsafe extern "C" fn game_specialnend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("sword"), 5.0, 90, 100, 30, 0, 4.0, 0.0, 0.0, 0.0, Some(0.0), Some(10.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 3.0);
        ATTACK(agent, 1, 1, Hash40::new("top"), 0.0, 361, 100, 0, 80, 10.0, 0.0, 8.0, 5.5, Some(0.0), Some(8.0), Some(9.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 1, Hash40::new("top"), 0.0, 361, 100, 0, 60, 10.0, 0.0, 8.0, -6.0, Some(0.0), Some(8.0), Some(21.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnendmdl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        ATTACK(agent, 0, 0, Hash40::new("sword"), 8.0, 90, 100, 30, 0, 4.0, 0.0, 0.0, 0.0, Some(0.0), Some(10.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 3.8);
        ATTACK(agent, 1, 1, Hash40::new("top"), 0.0, 361, 100, 0, 110, 12.0, 0.0, 8.0, 4.5, Some(0.0), Some(8.0), Some(10.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 1, Hash40::new("top"), 0.0, 361, 100, 0, 90, 12.0, 0.0, 8.0, -12.5, Some(0.0), Some(8.0), Some(27.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
    }
    frame(lua_state, 27.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 1, Hash40::new("top"), 0.0, 361, 100, 0, 80, 10.0, 0.0, 8.0, 5.5, Some(0.0), Some(8.0), Some(9.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 1, Hash40::new("top"), 0.0, 361, 100, 0, 60, 10.0, 0.0, 8.0, -6.0, Some(0.0), Some(8.0), Some(21.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 52.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialnendmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 6.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 11.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        ATTACK(agent, 0, 0, Hash40::new("sword"), 14.0, 90, 100, 30, 0, 4.0, 0.0, 0.0, 0.0, Some(0.0), Some(10.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 4.6);
        ATTACK(agent, 1, 1, Hash40::new("top"), 0.0, 361, 100, 0, 130, 14.0, 0.0, 8.0, 3.5, Some(0.0), Some(8.0), Some(11.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 1, Hash40::new("top"), 0.0, 361, 100, 0, 110, 14.0, 0.0, 8.0, -19.0, Some(0.0), Some(8.0), Some(34.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 0, false);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 1, Hash40::new("top"), 0.0, 361, 100, 0, 110, 12.0, 0.0, 8.0, 4.5, Some(0.0), Some(8.0), Some(10.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
        ATTACK(agent, 2, 1, Hash40::new("top"), 0.0, 361, 100, 0, 90, 12.0, 0.0, 8.0, -12.5, Some(0.0), Some(8.0), Some(27.5), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, true, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 38.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 50.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialnend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.72, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.00);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.30);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.00);
        tempest_ring(agent, 3.0, 8.0, -3.0, 1.60);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.00, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 24.0, -12.0, 0.60);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 1.80);
        LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 2.10);
        tempest_ring(agent, 12.0, 8.0, -8.0, 1.40);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.72, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.00);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.30);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.00);
        tempest_ring(agent, 3.0, 8.0, -3.0, 1.60);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.00, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 24.0, -12.0, 0.60);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 1.80);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 2.10);
        tempest_ring(agent, 12.0, 8.0, -8.0, 1.40);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnendmdl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.99, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.25);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.62);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.25);
        tempest_ring(agent, 3.0, 8.0, -3.0, 2.00);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 30.0, -12.0, 0.75);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 2.25);
        LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 2.62);
        tempest_ring(agent, 12.0, 8.0, -8.0, 1.75);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        tempest_ring(agent, 5.0, 8.0, 3.0, 2.88);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, false);
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnendmdl_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.99, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.25);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.62);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.25);
        tempest_ring(agent, 3.0, 8.0, -3.0, 2.00);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 30.0, -12.0, 0.75);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 2.25);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 2.62);
        tempest_ring(agent, 12.0, 8.0, -8.0, 1.75);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        tempest_ring(agent, 5.0, 8.0, 3.0, 2.88);
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnendmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 1.17, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.50);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.95);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.50);
        tempest_ring(agent, 3.0, 8.0, -3.0, 2.40);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.50, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 36.0, -12.0, 0.90);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 2.70);
        LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 3.15);
        tempest_ring(agent, 12.0, 8.0, -8.0, 2.10);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        tempest_ring(agent, 5.0, 8.0, 3.0, 3.45);
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, false);
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnendmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 1.17, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, 4.0, 1.50);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        tempest_ring(agent, 8.0, 8.0, -6.0, 1.95);
        FLASH(agent, 0.7, 1, 0.7, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        tempest_ring(agent, 14.0, 8.0, 8.0, 1.50);
        tempest_ring(agent, 3.0, 8.0, -3.0, 2.40);
        EFFECT(agent, Hash40::new("sys_windwave"), Hash40::new("top"), 0, 1, 8, 0, 0, 0, 1.50, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.95, 1.0);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        tempest_ring(agent, 16.0, 36.0, -12.0, 0.90);
    }
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        tempest_ring(agent, 7.0, 8.0, 5.0, 2.70);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        tempest_ring(agent, 2.0, 8.0, -2.0, 3.15);
        tempest_ring(agent, 12.0, 8.0, -8.0, 2.10);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        tempest_ring(agent, 5.0, 8.0, 3.0, 3.45);
        FLASH_FRM(agent, 20, 1, 1, 1, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 5, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_specialnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        let (alpha, size, rest) = match WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_N_WORK_INT_READY_LEVEL) {
            0 => (0.12, 0.6, 6.0),
            1 => (0.2, 0.8, 5.0),
            _ => (0.3, 1.0, 3.0),
        };
        if is_excute(agent) {
            FLASH(agent, 0.56, 1.0, 0.5, alpha);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, size, 3, 3, 3, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 3, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, size, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, rest);
    }
}

unsafe extern "C" fn effect_specialairnloop_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        let (alpha, size, rest) = match WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_N_WORK_INT_READY_LEVEL) {
            0 => (0.12, 0.6, 6.0),
            1 => (0.2, 0.8, 5.0),
            _ => (0.3, 1.0, 3.0),
        };
        if is_excute(agent) {
            FLASH(agent, 0.56, 1.0, 0.5, alpha);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, size, 3, 3, 3, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_spin_wind_s"), Hash40::new("top"), 0, 3, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, rest);
    }
}

unsafe extern "C" fn effect_specialnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        let (alpha, size, rest) = match WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_N_WORK_INT_READY_LEVEL) {
            0 => (0.12, 0.6, 6.0),
            1 => (0.2, 0.8, 5.0),
            _ => (0.3, 1.0, 3.0),
        };
        if is_excute(agent) {
            FLASH(agent, 1.0, 0.3, 0.3, alpha);
            EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 2, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, size, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, rest);
    }
}

unsafe extern "C" fn effect_specialairnloop_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    loop {
        let (alpha, size, rest) = match WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_N_WORK_INT_READY_LEVEL) {
            0 => (0.12, 0.6, 6.0),
            1 => (0.2, 0.8, 5.0),
            _ => (0.3, 1.0, 3.0),
        };
        if is_excute(agent) {
            FLASH(agent, 1.0, 0.3, 0.3, alpha);
            EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 2, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, rest);
    }
}

unsafe extern "C" fn game_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 90, 100, 0, 40, 8.5, 0.0, 6.5, 8.0, Some(0.0), Some(45.0), Some(8.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 7.0, 90, 100, 0, 40, 12.0, 0.0, 10.0, 0.0, Some(0.0), Some(10.0), Some(15.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 1, false);
    }
    frame(lua_state, 26.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialnendmdl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 27.0, 90, 100, 0, 30, 10.0, 0.0, 7.0, 8.0, Some(0.0), Some(50.0), Some(8.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 20.0, 90, 100, 0, 30, 13.0, 0.0, 10.0, 0.0, Some(0.0), Some(10.0), Some(15.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ATTACK(agent, 3, 0, Hash40::new("top"), 24.0, 90, 66, 0, 60, 8.8, 0.0, 6.0, 28.0, Some(0.0), Some(15.0), Some(28.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 4, 0, Hash40::new("top"), 19.3, 90, 66, 0, 60, 5.3, 0.0, 24.0, 28.0, Some(0.0), Some(26.0), Some(28.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 1, false);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialnendmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 6.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 32.0, 90, 100, 0, 30, 12.5, 0.0, 7.5, 8.0, Some(0.0), Some(60.0), Some(8.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 1, 0, Hash40::new("top"), 25.0, 90, 100, 0, 30, 16.0, 0.0, 11.0, 0.0, Some(0.0), Some(11.0), Some(15.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 1, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        ATTACK(agent, 3, 0, Hash40::new("top"), 28.3, 90, 66, 0, 60, 8.8, 0.0, 6.0, 28.0, Some(0.0), Some(15.0), Some(28.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 4, 0, Hash40::new("top"), 22.9, 90, 66, 0, 60, 5.3, 0.0, 24.0, 28.0, Some(0.0), Some(26.0), Some(28.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        ATTACK(agent, 5, 0, Hash40::new("top"), 24.7, 90, 67, 0, 60, 8.0, 0.0, 6.0, 44.0, Some(0.0), Some(10.0), Some(44.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        ATTACK(agent, 6, 0, Hash40::new("top"), 20.1, 90, 67, 0, 60, 5.3, 0.0, 18.0, 44.0, Some(0.0), Some(21.0), Some(44.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
    }
    frame(lua_state, 25.0);
    if is_excute(agent) {
        AttackModule::clear(boma, 1, false);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash_g"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnendmdl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.16, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.45, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.45, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash2_g"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.45, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_add"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash_g"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnendmdl_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.16, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.45, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash2"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.45, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_add"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialnendmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.36, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_ground"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.53, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash3_g"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_add2"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash_g"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano_middle"), Hash40::new("top"), 0, 0, 44, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash2_g"), Hash40::new("top"), 0, 0, 44, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairnendmax_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_dash_smoke"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 0.8, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 14.5, 0, 0, 0, 0, 1.36, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_dash_smoke"), true, true);
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        EFFECT(agent, Hash40::new("ike_volcano_max"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 0.9);
        EFFECT(agent, Hash40::new("ike_volcano_add4"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.53, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash3"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1.7, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_add2"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        FLASH(agent, 1, 0.3, 0.3, 0.3);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash"), Hash40::new("top"), 0, 0, 28, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_volcano_middle"), Hash40::new("top"), 0, 0, 44, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("ike_volcano_flash2"), Hash40::new("top"), 0, 0, 44, 0, 0, 0, 0.95, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 20, 1, 0.3, 0.3, 0);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_specialnstart_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_n07"));
    }
}

unsafe extern "C" fn sound_specialnendmax_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_ike_special_n01"));
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_ike_special_n02"));
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_n07"));
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_n09"));
    }
}

unsafe extern "C" fn game_specialsdash_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 90, 100, 0, 80, 5.0, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-5.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
}

unsafe extern "C" fn game_specialsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.5, 120, 100, 0, 60, 5.0, 0.0, 4.0, 5.0, Some(0.0), Some(4.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsdash_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 90, 100, 0, 80, 5.0, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-5.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
}

unsafe extern "C" fn game_specialairsend_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 1.5);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 5.0);
    frame(lua_state, 17.0);
    FT_MOTION_RATE(agent, 1.2);
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialshold_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 0.8);
}

unsafe extern "C" fn game_specialsattack_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialsdash_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..6 {
        if is_excute(agent) {
            speed_lines(agent, 1.4);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_specialairsdash_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..6 {
        if is_excute(agent) {
            speed_lines(agent, 1.4);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_specialsattack_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 5, 0, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
}

unsafe extern "C" fn effect_specialshold_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.8, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 10.0);
    }
}

unsafe extern "C" fn game_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

unsafe extern "C" fn game_specialshold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    wait(lua_state, 120.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
}

unsafe extern "C" fn game_specialsdash_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
}

unsafe extern "C" fn game_specialsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialairsend_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_specialsattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.5, 60, 80, 0, 65, 7.057, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(0.8), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.0, 60, 80, 0, 65, 7.057, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(0.8), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialsstart_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 4, 9, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 18.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.55);
            gold_aura(agent, 0.0, 0.9);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialshold_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.6);
            gold_aura(agent, 0.0, 1.0);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            FLASH(agent, 1, 0.8, 0.1, 0.35);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
    }
}

unsafe extern "C" fn effect_specialsdash_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for i in 0..9 {
        if is_excute(agent) {
            speed_lines(agent, 1.1);
            if i % 2 == 0 {
                gold_aura(agent, -3.0, 1.0);
            }
            if (1..4).contains(&i) {
                FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
            }
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialairsdash_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for i in 0..9 {
        if is_excute(agent) {
            speed_lines(agent, 1.1);
            if i % 2 == 0 {
                gold_aura(agent, -3.0, 1.0);
            }
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialsattack_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.5);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.8, 0.1, 0.6);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, 14, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 6, 14, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    if sv_animcmd::get_value_float(lua_state, *SO_VAR_FLOAT_LR) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack"), -1);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        }
        frame(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack_r"), -1);
        }
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), true, true);
    }
}

unsafe extern "C" fn game_specialhi2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::set_float(boma, 0.98, *FIGHTER_IKE_STATUS_SPECIAL_HI_WORK_FLOAT_JUMP_MUL_2);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_FINAL);
        ArticleModule::generate_article(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, false, -1);
        ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 75, 100, 0, 50, 3.5, 0.0, 5.0, 7.0, Some(0.0), Some(5.0), Some(8.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 1, 0, Hash40::new("top"), 9.0, 70, 100, 0, 50, 1.5, 0.0, 3.0, 15.0, Some(0.0), Some(7.0), Some(15.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 2, 0, Hash40::new("top"), 9.0, 70, 100, 0, 50, 3.5, 0.0, 5.0, 19.0, Some(0.0), Some(5.0), Some(7.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 3, 0, Hash40::new("top"), 9.0, 61, 100, 0, 50, 3.5, 0.0, 13.5, 7.0, Some(0.0), Some(13.5), Some(8.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 4, 0, Hash40::new("top"), 9.0, 70, 100, 0, 50, 1.5, 0.0, 11.5, 15.0, Some(0.0), Some(15.5), Some(15.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 5, 0, Hash40::new("top"), 9.0, 70, 100, 0, 50, 3.5, 0.0, 13.5, 19.0, Some(0.0), Some(13.5), Some(7.0), 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_HI_FLAG_TRANS_JUMP);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    if is_excute(agent) {
        leap_angle(agent, -35.0);
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        leap_angle(agent, -35.0);
        WorkModule::set_float(boma, 4.0, *FIGHTER_IKE_STATUS_SPECIAL_HI_WORK_FLOAT_SLIDEGAP_RECOVER_FRAME_INIT);
        WorkModule::set_float(boma, 4.0, *FIGHTER_IKE_STATUS_SPECIAL_HI_WORK_FLOAT_SLIDEGAP_RECOVER_FRAME);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        leap_angle(agent, 0.0);
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 367, 100, 50, 0, 9.0, 0.0, 16.0, 14.0, Some(0.0), Some(8.0), Some(14.0), 0.5, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 41.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_HI_FLAG_CONTROL);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 47.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, ArticleOperationTarget(0));
    }
}

unsafe extern "C" fn game_specialhi3_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        camera!(agent, *MA_MSC_CMD_CAMERA_CAM_OFFSET, 0.0, -20.0);
        KineticModule::clear_speed_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.0, -5.0);
        ATTACK(agent, 0, 0, Hash40::new("sword"), 5.0, 50, 30, 0, 120, 6.5, 0.0, 6.8, -1.0, Some(0.0), Some(6.8), Some(-12.0), 0.5, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 1, 0, Hash40::new("sword"), 5.0, 275, 100, 165, 0, 4.8, 0.0, 6.8, -1.0, Some(0.0), Some(6.8), Some(-13.0), 0.5, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        AttackModule::set_no_finish_camera(boma, 1, true, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("sword"), 5.0, 50, 50, 0, 0, 4.8, 0.0, 6.8, -1.0, None, None, None, 0.5, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        ATTACK(agent, 1, 0, Hash40::new("sword"), 5.0, 275, 100, 150, 0, 4.8, 0.0, 6.8, -1.0, None, None, None, 0.5, 0.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
}

unsafe extern "C" fn game_specialhi4_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 80, 155, 0, 70, 10.0, 0.0, 6.0, 11.8, Some(0.0), Some(11.0), Some(11.8), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi2_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_tenku_start"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_tenku_start"), true, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("haver"), 0, 8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn game_specialhi2_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_IKE_INSTANCE_WORK_ID_FLAG_SWORD_FINAL);
        ArticleModule::generate_article(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, false, -1);
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 55, 100, 94, 0, 10.0, 0.0, 7.0, 19.0, None, None, None, 0.8, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, true, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.53846);
    if ArticleModule::is_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD) {
        ArticleModule::set_rate(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, 1.0 / 0.53846);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_HI_FLAG_TRANS_JUMP);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 23.0);
    FT_MOTION_RATE(agent, 1.0);
    if ArticleModule::is_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD) {
        ArticleModule::set_rate(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, 1.0 / 1.0);
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_HI_FLAG_CONTROL);
        WorkModule::set_float(boma, 4.0, *FIGHTER_IKE_STATUS_SPECIAL_HI_WORK_FLOAT_SLIDEGAP_RECOVER_FRAME_INIT);
        WorkModule::set_float(boma, 4.0, *FIGHTER_IKE_STATUS_SPECIAL_HI_WORK_FLOAT_SLIDEGAP_RECOVER_FRAME);
    }
    frame(lua_state, 30.0);
    FT_MOTION_RATE(agent, 0.27272);
    if ArticleModule::is_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD) {
        ArticleModule::set_rate(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, 1.0 / 0.27272);
    }
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 45, 100, 80, 0, 9.0, 0.0, 16.0, 14.0, Some(0.0), Some(8.0), Some(14.0), 0.5, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 41.0);
    FT_MOTION_RATE(agent, 1.0);
    if ArticleModule::is_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD) {
        ArticleModule::set_rate(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, 1.0 / 1.0);
    }
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 44.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 47.0);
    if is_excute(agent) {
        ArticleModule::remove_exist(boma, *FIGHTER_IKE_GENERATE_ARTICLE_SWORD, ArticleOperationTarget(0));
    }
}

unsafe extern "C" fn game_specialhi4_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_ALWAYS, 0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 30, 159, 0, 23, 10.0, 0.0, 6.0, 20.0, Some(0.0), Some(6.0), Some(15.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 8.0, 30, 168, 0, 21, 10.0, 0.0, 6.0, 30.0, Some(0.0), Some(6.0), Some(25.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 30, 171, 0, 22, 10.0, 0.0, 6.0, 40.0, Some(0.0), Some(6.0), Some(35.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 30, 177, 0, 23, 10.0, 0.0, 6.0, 50.0, Some(0.0), Some(6.0), Some(45.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 10, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 1.55555);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        damage!(agent, *MA_MSC_DAMAGE_DAMAGE_NO_REACTION, *DAMAGE_NO_REACTION_MODE_NORMAL, 0);
    }
    frame(lua_state, 25.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_specialhi4_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_tenku_sword3"), false, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 10, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_score_aura"), Hash40::new("top"), 0, 0, 8, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.55, 0.85, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.8);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_score_aura"), Hash40::new("top"), 0, 0, 25, 0, 0, 0, 0.65, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.55, 0.85, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.8);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_score_aura"), Hash40::new("top"), 0, 0, 35, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.55, 0.85, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.4);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 25, 0, 0, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_score_aura"), Hash40::new("top"), 0, 0, 45, 0, 0, 0, 0.4, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 0.55, 0.85, 1.0);
        LAST_EFFECT_SET_RATE(agent, 2.4);
    }
}

unsafe extern "C" fn game_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SHIELD);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_XLU);
    }
    frame(lua_state, 22.0);
    FT_MOTION_RATE(agent, 1.375);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SHIELD);
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_NORMAL);
    }
    frame(lua_state, 38.0);
    FT_MOTION_RATE(agent, 1.90476);
    frame(lua_state, 59.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SHIELD);
    }
    frame(lua_state, 18.0);
    if is_excute(agent) {
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_XLU);
    }
    frame(lua_state, 36.0);
    FT_MOTION_RATE(agent, 1.65217);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SHIELD);
        HIT_NODE(agent, Hash40::new("head"), *HIT_STATUS_NORMAL);
    }
    frame(lua_state, 59.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn game_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.111, 80, 110, 0, 25, 9.0, 0.0, 8.0, 18.0, Some(0.0), Some(8.0), Some(5.0), 2.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        AttackModule::set_force_reaction(boma, 0, true, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            AttackModule::set_optional_hit_sound(boma, 0, Hash40::new("se_ike_criticalhit"));
        }
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.3);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_speciallwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 20.0);
    for _ in 0..20 {
        if is_excute(agent) {
            KineticModule::clear_speed_all(boma);
        }
        wait(lua_state, 0.05);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 361, 70, 0, 90, 9.0, 0.0, 8.0, 18.0, Some(0.0), Some(8.0), Some(5.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        AttackModule::set_force_reaction(boma, 0, true, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            AttackModule::set_optional_hit_sound(boma, 0, Hash40::new("se_ike_criticalhit"));
        }
    }
    frame(lua_state, 8.0);
    FT_MOTION_RATE(agent, 1.3);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_counter"), Hash40::new("top"), 0, 10, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..2 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 1, 1, 0, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_counter"), Hash40::new("top"), 0, 10, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 1, 1, 1, 0.75);
    }
    wait(lua_state, 1.0);
    for _ in 0..4 {
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.7, 0.7, 0.5);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH(agent, 1, 0, 0, 0.31);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("ike_counter_success"), Hash40::new("top"), 0, 16, -1, 0, 90, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_counter_flash"), Hash40::new("top"), 0, 16, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.5);
        AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword5"), Hash40::new("tex_ike_sword2"), 6, Hash40::new("sword"), 0.0, 1.0, 0.0, Hash40::new("sword"), 0.0, 16.2, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.5, 0.1);
        FLASH(agent, 1, 1, 0, 0.31);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        AFTER_IMAGE_OFF(agent, 4);
        COL_NORMAL(agent);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
}

unsafe extern "C" fn effect_speciallwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.25, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("ike_counter_success"), Hash40::new("top"), 0, 16, -1, 0, 90, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_counter_flash"), Hash40::new("top"), 0, 16, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword5"), Hash40::new("tex_ike_sword2"), 10, Hash40::new("sword"), 0.0, 1.0, 0.0, Hash40::new("sword"), 0.0, 16.2, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.5, 0.1);
        FLASH(agent, 1, 0, 0, 0.31);
        EFFECT_FOLLOW(agent, Hash40::new("ike_counter_attack"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 15, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 15, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        AFTER_IMAGE_OFF(agent, 5);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn effect_specialairlwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_counter_success"), Hash40::new("top"), 0, 16, -1, 0, 90, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_counter_flash"), Hash40::new("top"), 0, 16, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword5"), Hash40::new("tex_ike_sword2"), 6, Hash40::new("sword"), 0.0, 1.0, 0.0, Hash40::new("sword"), 0.0, 16.2, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.5, 0.1);
        FLASH(agent, 1, 1, 0, 0.31);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 18, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        AFTER_IMAGE_OFF(agent, 4);
        COL_NORMAL(agent);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1.5, 4, 4, 4, 0, 0, 360, true);
    }
}

unsafe extern "C" fn effect_specialairlwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("ike_counter_success"), Hash40::new("top"), 0, 16, -1, 0, 90, 0, 1.1, 0, 0, 0, 0, 0, 0, false);
    }
    if WorkModule::is_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_LW_FLAG_SPECIAL_EFFECT) {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_counter_flash"), Hash40::new("top"), 0, 16, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword2"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        AFTER_IMAGE4_ON_arg29(agent, Hash40::new("tex_ike_sword5"), Hash40::new("tex_ike_sword2"), 10, Hash40::new("sword"), 0.0, 1.0, 0.0, Hash40::new("sword"), 0.0, 16.2, 0.0, true, Hash40::new("null"), Hash40::new("sword"), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0, *EFFECT_AXIS_X, 0, *TRAIL_BLEND_ALPHA, 101, *TRAIL_CULL_NONE, 1.5, 0.1);
        FLASH(agent, 1, 0, 0, 0.31);
        EFFECT_FOLLOW(agent, Hash40::new("ike_counter_attack"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 15, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_RATE(agent, 1.4);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 10, 15, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword2"), false, true);
        AFTER_IMAGE_OFF(agent, 5);
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn sound_speciallw_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 9.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_elec_m_damage"));
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_l01"));
    }
}

unsafe extern "C" fn sound_speciallw_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 11.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_l01"));
    }
}

unsafe extern "C" fn sound_speciallwhit_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_ike_special_l02"));
        PLAY_SE_REMAIN(agent, Hash40::new("se_common_elec_m_damage"));
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_ike_swing_ll"));
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("vc_ike_special_l01"));
    }
}

unsafe extern "C" fn sound_speciallwhit_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_ike_special_l02"));
        PLAY_SE_REMAIN(agent, Hash40::new("vc_ike_special_l01"));
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE_REMAIN(agent, Hash40::new("se_ike_attackair_l01"));
    }
}

unsafe extern "C" fn game_specialsstart_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.588);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

unsafe extern "C" fn game_specialsstart_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

unsafe extern "C" fn game_specialsdash_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 30;
    let rate = (charge as f32 / 30.0).clamp(0.0, 1.0);
    let power = if full { 1.17 } else { 0.975 + 0.758 * rate };
    if is_excute(agent) {
        if full && MotionModule::frame(boma) < 2.0 {
            let speed = 8.83 * PostureModule::lr(boma);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
            sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.3, 0.0);
        }
    }
    frame(lua_state, 3.0);
    if full {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 25, 100, 103, 0, 6.31, 0.0, 8.4, 12.5, Some(0.0), Some(8.4), Some(8.8), 0.54, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
            ATTACK(agent, 1, 0, Hash40::new("top"), power, 366, 100, 71, 0, 6.31, 0.0, 8.4, 12.5, Some(0.0), Some(8.4), Some(8.8), 0.62, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 25, 100, 103, 0, 6.31, 0.0, 8.4, 12.8, Some(0.0), Some(8.4), Some(10.4), 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
            ATTACK(agent, 1, 0, Hash40::new("top"), power, 366, 100, 71, 0, 6.31, 0.0, 8.4, 12.8, Some(0.0), Some(8.4), Some(10.4), 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        StatusModule::change_status_request_from_script(boma, *FIGHTER_IKE_STATUS_KIND_SPECIAL_S_ATTACK, false);
    }
}

unsafe extern "C" fn game_specialsdash_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) >= 50;
    if is_excute(agent) {
        if full && MotionModule::frame(boma) < 2.0 {
            let speed = 14.99 * PostureModule::lr(boma);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
            sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.54, 0.0);
        }
    }
}

unsafe extern "C" fn game_specialairsdash_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 30;
    let rate = (charge as f32 / 30.0).clamp(0.0, 1.0);
    let power = if full { 1.24 } else { 0.72 + 0.84 * rate };
    if is_excute(agent) {
        if full && MotionModule::frame(boma) < 2.0 {
            let speed = 10.6 * PostureModule::lr(boma);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
            sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.02, 0.0);
        }
    }
    frame(lua_state, 3.0);
    if full {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 25, 100, 103, 0, 6.31, 0.0, 8.4, 12.5, Some(0.0), Some(8.4), Some(8.8), 0.7, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
            ATTACK(agent, 1, 0, Hash40::new("top"), power, 366, 100, 71, 0, 6.31, 0.0, 8.4, 12.5, Some(0.0), Some(8.4), Some(8.8), 0.7, 0.5, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 25, 100, 103, 0, 6.31, 0.0, 8.4, 12.8, Some(0.0), Some(8.4), Some(10.4), 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
            ATTACK(agent, 1, 0, Hash40::new("top"), power, 366, 100, 71, 0, 6.31, 0.0, 8.4, 12.8, Some(0.0), Some(8.4), Some(10.4), 0.8, 0.5, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 7, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_SWORD);
        }
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        StatusModule::change_status_request_from_script(boma, *FIGHTER_IKE_STATUS_KIND_SPECIAL_S_ATTACK, false);
    }
}

unsafe extern "C" fn game_specialairsdash_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) >= 50;
    if is_excute(agent) {
        if full && MotionModule::frame(boma) < 2.0 {
            let speed = 10.2 * PostureModule::lr(boma);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed, 0.0);
            sv_kinetic_energy!(set_brake, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.357, 0.0);
        }
    }
}

unsafe extern "C" fn game_specialsattack_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 30;
    let rate = (charge as f32 / 30.0).clamp(0.0, 1.0);
    let power = 1.93 + 1.5 * rate;
    frame(lua_state, 1.0);
    if full {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 3.84, 55, 77, 0, 62, 13.0, 0.0, 8.4, 12.6, Some(0.0), Some(8.4), Some(10.55), 1.54, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_SWORD);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 55, 39, 0, 97, 10.2, 0.0, 8.4, 14.0, Some(0.0), Some(8.4), Some(12.6), 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_SWORD);
        }
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialsattack_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 50;
    let rate = (charge as f32 / 50.0).clamp(0.0, 1.0);
    let left = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_DASH_COUNT);
    let strong = left >= 11;
    let power = if strong { 7.05 + 5.48 * rate } else { 4.5 + 3.5 * rate };
    frame(lua_state, 1.0);
    if full {
        if strong {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("top"), 12.8, 120, 72, 0, 89, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.54, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
            }
        } else {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("top"), 11.52, 120, 72, 0, 95, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.54, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
            }
        }
    } else {
        if strong {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("top"), power, 120, 88, 0, 70, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
            }
        } else {
            if is_excute(agent) {
                ATTACK(agent, 0, 0, Hash40::new("top"), power, 120, 88, 0, 70, 6.5, 0.0, 8.4, 11.2, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
            }
        }
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 30;
    let rate = (charge as f32 / 30.0).clamp(0.0, 1.0);
    let power = 1.8 + 2.1 * rate;
    frame(lua_state, 1.0);
    if full {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 4.36, 55, 41, 0, 58, 7.8, 0.0, 8.4, 19.3, Some(0.0), Some(8.4), Some(10.7), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_SWORD);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 55, 7, 0, 97, 10.8, 0.0, 8.4, 13.8, Some(0.0), Some(8.4), Some(12.4), 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_SWORD);
        }
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let charge = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT);
    let full = charge >= 50;
    let rate = (charge as f32 / 50.0).clamp(0.0, 1.0);
    let left = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_DASH_COUNT);
    let power = if left >= 8 { 4.8 + 5.6 * rate } else { 3.0 + 3.5 * rate };
    frame(lua_state, 1.0);
    if full {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), 10.4, 120, 67, 0, 68, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        }
    } else {
        if is_excute(agent) {
            ATTACK(agent, 0, 0, Hash40::new("top"), power, 120, 88, 0, 70, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        }
    }
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialsstart_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 4, 9, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 18.0);
    let mut puffs = 0;
    loop {
        let (x, size): (f32, f32) = if puffs < 2 { (-5.0, 0.5) } else if puffs < 4 { (-7.0, 0.75) } else { (-9.0, 1.0) };
        puffs += 1;
        if is_excute(agent) {
            FLASH(agent, 1, 0.45, 0.1, 0.45);
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), x, 0, 0, 0, 0, 0, size, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 5, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialshold_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.98, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -9, 0, 0, 0, 0, 0, 1.0, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_specialsdash_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.45, 0.1, 0.35);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.98, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 11.6, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialsattack_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) >= 30;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.5);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_hit_fire"), Hash40::new("top"), 0, 9, 14, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_bomb_b"), Hash40::new("top"), 0, 6, 14, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    let slash = Hash40::new(if PostureModule::lr(boma) < 0.0 { "ike_iaigiri_attack" } else { "ike_iaigiri_attack_r" });
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, slash, Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::set_disable_render_offset_last(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, slash, -1);
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.98, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 5, 0, 0, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
        EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 3, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 7, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_specialsattack_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_ike_special_s02"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
        PLAY_SE(agent, Hash40::new("se_common_bomb_s"));
    }
}

unsafe extern "C" fn effect_specialairsdash_c8(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 1, 0.45, 0.1, 0.35);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.98, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_damage_fire"), Hash40::new("top"), 0, 8, 11.6, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialsstart_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 4, 9, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 18.0);
    let mut puffs = 0;
    loop {
        let (x, size): (f32, f32) = if puffs < 3 { (-5.0, 0.5) } else if puffs < 6 { (-7.0, 0.75) } else { (-9.0, 1.0) };
        puffs += 1;
        if is_excute(agent) {
            FLASH(agent, 0.7, 0.3, 1, 0.45);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), x, 0, 0, 0, 0, 0, size, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            COL_NORMAL(agent);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 5, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialshold_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -9, 0, 0, 0, 0, 0, 1.0, 15, 0, 4, 0, 0, 0, false);
        }
        wait(lua_state, 12.0);
    }
}

unsafe extern "C" fn effect_specialsdash_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 0.7, 0.3, 1, 0.35);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..6 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8, 12.8, 0, 0, 0, 1.28, 0, 0, 0, 0, 0, 0, true);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialsattack_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let full = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) >= 50;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.5);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT(agent, Hash40::new("sys_hit_elec"), Hash40::new("top"), 0, 9, 14, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 9, 12, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    let slash = Hash40::new(if PostureModule::lr(boma) < 0.0 { "ike_iaigiri_attack" } else { "ike_iaigiri_attack_r" });
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, slash, Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::set_disable_render_offset_last(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, slash, -1);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 5, 0, 0, 0, 0, 0, 0.85, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 8, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 3, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
        LAST_EFFECT_SET_RATE(agent, 0.8);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) && full {
        LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), 7, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_specialsattack_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        STOP_SE(agent, Hash40::new("se_ike_special_s02"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
        PLAY_SE(agent, Hash40::new("se_common_electric_hit_l"));
    }
}

unsafe extern "C" fn effect_specialsend_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 1.0);
    let full = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) >= 50;
    for (x, size) in [(5.0f32, 0.85f32), (3.0, 0.6), (7.0, 0.5)] {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 8, 0, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
            if full {
                LANDING_EFFECT(agent, Hash40::new("sys_sliding_smoke"), Hash40::new("top"), x, 0, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, false);
            }
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialairsdash_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        FLASH(agent, 0.7, 0.3, 1, 0.35);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for _ in 0..4 {
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 1.12, 0, 0, 0, 0, 0, 0, true);
            EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("top"), 0, 8, 12.8, 0, 0, 0, 1.28, 0, 0, 0, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialairsend_c9(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 1.0);
}

unsafe extern "C" fn game_specialsdash_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.9 + 0.7 * charge, 60, 7, 0, 35, 2.6, 0.0, 7.0, 4.0, Some(0.0), Some(7.0), Some(-4.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialairsdash_c6(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.6 + 0.7 * charge, 60, 1, 0, 34, 6.5, 0.0, 7.0, 4.0, Some(0.0), Some(7.0), Some(-4.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 3, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
}

unsafe extern "C" fn game_specialsattack_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.6, 60, 89, 0, 80, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.1, 60, 94, 0, 81, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialsend_c7(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.2);
}

unsafe extern "C" fn game_specialairsend_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_END_NO_LANDING);
    }
}

unsafe extern "C" fn effect_specialsdash_c7(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairsdash_c7(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -2, 0, 180, 0, 1, true);
    }
    config::vanilla_acmd(agent, "effect_specialairsdash");
}

unsafe extern "C" fn game_specialsattack_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 30, 88, 0, 68, 6.5, 0.0, 8.4, 17.8, Some(0.0), Some(8.4), Some(13.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c10(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 30, 84, 0, 66, 6.5, 0.0, 8.4, 17.8, Some(0.0), Some(8.4), Some(13.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialsstart_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 4, 9, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 18.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.55);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.4, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 2, 1, 1, 1, 0);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
            FLASH(agent, 0.2, 0.5, 1, 0.25);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 1, 0, 0.2, 1, 0);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialshold_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 0.8);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn effect_specialairsstart_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 4, 9, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 18.0);
    loop {
        if is_excute(agent) {
            FLASH(agent, 1, 1, 1, 0.55);
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 0.6, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.4, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 2, 1, 1, 1, 0);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
            FLASH(agent, 0.2, 0.5, 1, 0.25);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 1, 0, 0.2, 1, 0);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialairshold_c10(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 0.8);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 4.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 5.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn game_specialsattack_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 7.5, 60, 88, 0, 69, 6.5, 0.0, 8.4, 17.8, Some(0.0), Some(8.4), Some(13.7), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.765);
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialairsattack_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 60, 86, 0, 69, 6.5, 0.0, 8.4, 17.8, Some(0.0), Some(8.4), Some(13.7), 0.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 1.629);
    frame(lua_state, 12.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialsend_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.765);
}

unsafe extern "C" fn game_specialairsend_c11(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.629);
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_END_NO_LANDING);
    }
}

unsafe extern "C" fn effect_specialshold_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_specialairshold_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_hold"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
        LAST_EFFECT_SET_RATE(agent, 1.5);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    loop {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -5, 0, 0, 0, 0, 0, 1, 15, 0, 4, 0, 0, 0, false);
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.5, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 3.0);
        if is_excute(agent) {
            EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("sword"), 0, 10, 0, 0, 0, 0, 0.75, 3, 10, 3, 0, 0, 0, true);
        }
        wait(lua_state, 2.0);
    }
}

unsafe extern "C" fn effect_specialsdash_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 5.0);
    for _ in 0..3 {
        if is_excute(agent) {
            FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        }
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, 0, 0, 180, 0, 1.2, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
        wait(lua_state, 4.0);
    }
}

unsafe extern "C" fn effect_specialairsdash_c11(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, 0, 0, 180, 0, 1.2, true);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 4.0);
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 9, 0, 0, 180, 0, 1.2, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
        wait(lua_state, 3.0);
    }
}

unsafe extern "C" fn game_specialsdash_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.86 + 0.85 * charge, 367, 126, 80, 0, 9.8, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-3.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_SWORD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 3.1 + 0.1 * charge, 60, 90, 0, 122, 15.4, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialsdash_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn effect_specialshold_c12(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specialshold");
}
unsafe extern "C" fn game_specialairsdash_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.86 + 0.85 * charge, 367, 126, 80, 0, 9.8, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-3.0), 0.5, 1.0, *ATTACK_SETOFF_KIND_THRU, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_SWORD);
        AttackModule::set_attack_keep_rumble(boma, 0, true);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 70.0).min(1.0);
        AttackModule::clear_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.1 + 0.5 * charge, 60, 52, 0, 124, 15.4, 0.0, 8.0, 7.0, Some(0.0), Some(8.0), Some(-3.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}
unsafe extern "C" fn effect_specialairsdash_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_damage_elec"), Hash40::new("hip"), 0, 0, 0, 0, 0, 0, 0.8, 4, 4, 4, 0, 0, 0, false);
        FLASH(agent, 0.08, 0.661, 1, 0.25);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}
unsafe extern "C" fn effect_specialairshold_c12(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, true);
    }
    config::vanilla_acmd(agent, "effect_specialairshold");
}
unsafe extern "C" fn game_specialsend_c12(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 1.44);
}
unsafe extern "C" fn game_specialairsend_c12(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.91);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_END_NO_LANDING);
    }
}
unsafe extern "C" fn game_specialsdash_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for tick in 1..14 {
        frame(lua_state, tick as f32);
        if is_excute(agent) {
            let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 46.0).min(1.0);
            match tick {
                1 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 9.3 + 14.7 * charge, 45, 98, 0, 111, 6.5, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                    AttackModule::set_attack_keep_rumble(boma, 0, true);
                }
                3 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 6.2 + 9.8 * charge, 60, 85, 0, 90, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                5 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 3.1 + 4.9 * charge, 60, 65, 0, 50, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                8 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 1.2 + 2.0 * charge, 60, 45, 0, 34, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                13 => { AttackModule::clear_all(boma); }
                _ => {}
            }
            let (tap, full) = match tick {
                1..=2 => (9.6, 11.2),
                3..=4 => (7.3, 8.6),
                5..=7 => (4.6, 5.3),
                _ => (1.1, 1.3)
            };
            let speed = if AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) { 0.0 } else { tap + (full - tap) * charge };
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed * PostureModule::lr(boma), 0.0);
        }
    }
}

unsafe extern "C" fn effect_specialsdash_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.21, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    for tick in 1..13 {
        frame(lua_state, tick as f32);
        if is_excute(agent) {
            if tick == 2 {
                EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
                EffectModule::enable_sync_init_pos_last(boma);
            }
            if tick % 4 == 1 && tick > 1 {
                FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
            }
            match if tick < 12 { (tick - 1) % 3 } else { 2 } {
                0 => { FLASH(agent, 1, 1, 1, 0.471); }
                1 => { FLASH(agent, 1, 1, 1, 0.196); }
                _ => { COL_NORMAL(agent); }
            }
        }
    }
}

unsafe extern "C" fn game_specialairsdash_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    for tick in 1..14 {
        frame(lua_state, tick as f32);
        if is_excute(agent) {
            let charge = (WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32 / 46.0).min(1.0);
            match tick {
                1 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 6.2 + 13.3 * charge, 45, 108, 0, 113, 6.5, 0.0, 7.0, 5.0, Some(0.0), Some(7.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                    AttackModule::set_attack_keep_rumble(boma, 0, true);
                }
                3 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 4.1 + 8.9 * charge, 60, 82, 0, 90, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                5 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 2.1 + 4.4 * charge, 60, 60, 0, 48, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                8 => {
                    ATTACK(agent, 0, 0, Hash40::new("top"), 0.8 + 1.8 * charge, 60, 34, 0, 33, 6.5, 0.0, 6.0, 5.0, Some(0.0), Some(6.0), Some(-5.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
                }
                13 => { AttackModule::clear_all(boma); }
                _ => {}
            }
            let (tap, full) = match tick {
                1..=2 => (8.5, 10.7),
                3..=4 => (6.5, 8.1),
                5..=7 => (4.1, 5.1),
                _ => (1.0, 1.3)
            };
            let speed = if AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT) { 0.0 } else { tap + (full - tap) * charge };
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed * PostureModule::lr(boma), 0.0);
        }
    }
}

unsafe extern "C" fn effect_specialairsdash_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 2, 6.5, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    for tick in 1..13 {
        frame(lua_state, tick as f32);
        if is_excute(agent) {
            if tick == 2 {
                EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
                EffectModule::enable_sync_init_pos_last(boma);
            }
            match if tick < 12 { (tick - 1) % 3 } else { 2 } {
                0 => { FLASH(agent, 1, 1, 1, 0.471); }
                1 => { FLASH(agent, 1, 1, 1, 0.196); }
                _ => { COL_NORMAL(agent); }
            }
        }
    }
}

unsafe extern "C" fn game_specialsstart_c13(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.56);
    frame(lua_state, 16.0);
    FT_MOTION_RATE(agent, 0.7);
    frame(lua_state, 18.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

static mut STRIKE: [(f32, bool); 8] = [(0.0, false); 8];

unsafe extern "C" fn game_specialsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let count = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32;
        let charge = (count / 92.0).min(1.0);
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = (charge, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        let count = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32;
        let charge = (count / 92.0).min(1.0);
        let speed = 7.42 + 2.35 * charge;
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed * PostureModule::lr(boma), 0.0);
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn effect_specialsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 12.75 + 9.92 * charge } else { 13.50 + 10.50 * charge };
        let kbg = if back { (91.00 - 6.00 * charge).round() } else { (91.00 - 10.00 * charge).round() };
        let bkb = if back { (81.00 - 10.00 * charge).round() as i32 } else { (78.00 - 10.00 * charge).round() as i32 };
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 67, kbg, 0, bkb, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.0);
}

unsafe extern "C" fn effect_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        if PostureModule::lr(boma) < 0.0 {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        } else {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        }
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, if back { 0.9 } else { 1.1 }, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.4, 12.8, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack"), -1);
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack_r"), -1);
        FLASH(agent, 1, 1, 0, 0.314);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
}

unsafe extern "C" fn sound_specialsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_ike_special_s01"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s02"));
    }
}

unsafe extern "C" fn sound_specialsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_landing02"));
        STOP_SE(agent, Hash40::new("se_ike_special_s02"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
}

unsafe extern "C" fn game_specialairsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        let count = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32;
        let charge = (count / 92.0).min(1.0);
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = (charge, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 1.8);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 1.6);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 1.4);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 1.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 1.0);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.8);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.6);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.4);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        let count = WorkModule::get_int(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_WORK_INT_CHARGE_COUNT) as f32;
        let charge = (count / 92.0).min(1.0);
        let speed = 6.59 + 2.72 * charge;
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, speed * PostureModule::lr(boma), 0.0);
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn effect_specialairsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.588);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.392);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (charge, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, 0.0, 2.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        let damage = if back { 8.50 + 9.92 * charge } else { 9.00 + 10.50 * charge };
        let kbg = if back { (95.00 - 5.00 * charge).round() } else { (96.00 - 10.00 * charge).round() };
        let bkb = if back { (83.00 - 9.00 * charge).round() as i32 } else { (81.00 - 9.00 * charge).round() as i32 };
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, 67, kbg, 0, bkb, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.9);
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_END_NO_LANDING);
    }
}

unsafe extern "C" fn effect_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        if PostureModule::lr(boma) < 0.0 {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        } else {
            EFFECT_FOLLOW(agent, Hash40::new("ike_iaigiri_attack_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
            EffectModule::set_disable_render_offset_last(boma);
        }
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.4, 12.8, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        LAST_EFFECT_SET_COLOR(agent, 1.0, 0.8, 0.2);
    }
    frame(lua_state, 11.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack"), -1);
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack_r"), -1);
        FLASH(agent, 1, 1, 0, 0.314);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 0, 0.196);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
}

unsafe extern "C" fn sound_specialairsdash_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("vc_ike_special_s01"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s02"));
    }
}

unsafe extern "C" fn sound_specialairsend_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_landing02"));
        STOP_SE(agent, Hash40::new("se_ike_special_s02"));
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_ike_special_s03"));
    }
}

unsafe extern "C" fn game_specialsstart_c4(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 2.47);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

unsafe extern "C" fn game_specialsdash_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = (0.0, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 14.6 * PostureModule::lr(boma), 0.0);
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn effect_specialsdash_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.1);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_h_smoke_b"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.7);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 7.29 } else { 7.50 };
        let angle = if back { 72 } else { 92 };
        let kbg = if back { 75 } else { 78 };
        let bkb = if back { 74 } else { 76 };
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, angle, kbg, 0, bkb, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.11);
}

unsafe extern "C" fn effect_specialsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        let slash = if PostureModule::lr(boma) < 0.0 { Hash40::new("ike_iaigiri_attack") } else { Hash40::new("ike_iaigiri_attack_r") };
        EFFECT_FOLLOW(agent, slash, Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::set_disable_render_offset_last(boma);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.4, 12.8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        } else {
            LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 6, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
        }
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack"), -1);
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack_r"), -1);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
}

unsafe extern "C" fn game_specialairsdash_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize] = (0.0, ControlModule::get_stick_x(boma) * PostureModule::lr(boma) < -0.5);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.857);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.807);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.757);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.707);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.657);
    }
    frame(lua_state, 6.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.607);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.557);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.507);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 13.9 * PostureModule::lr(boma), 0.0);
        VisibilityModule::set_whole(boma, false);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_XLU), 0);
        JostleModule::set_status(boma, false);
    }
}

unsafe extern "C" fn effect_specialairsdash_c5(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FLASH(agent, 1, 1, 1, 0.1);
    }
    frame(lua_state, 4.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 10, 1, 1, 1, 0.7);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

unsafe extern "C" fn game_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        VisibilityModule::set_whole(boma, true);
        HitModule::set_whole(boma, app::HitStatus(*HIT_STATUS_NORMAL), 0);
        JostleModule::set_status(boma, true);
        if back {
            PostureModule::reverse_lr(boma);
            PostureModule::update_rot_y_lr(boma);
        }
        SET_SPEED_EX(agent, if back { -0.5 } else { 0.5 }, 1.2, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_ATTACK_END);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        let damage = if back { 5.54 } else { 5.70 };
        let angle = if back { 72 } else { 92 };
        let kbg = if back { 69 } else { 72 };
        let bkb = if back { 72 } else { 73 };
        ATTACK(agent, 0, 0, Hash40::new("top"), damage, angle, kbg, 0, bkb, 6.5, 0.0, 8.4, 14.8, Some(0.0), Some(8.4), Some(10.7), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cutup"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_IKE, *ATTACK_REGION_SWORD);
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    FT_MOTION_RATE(agent, 4.9);
    frame(lua_state, 26.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_END_NO_LANDING);
    }
}

unsafe extern "C" fn effect_specialairsend_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    let (_, back) = STRIKE[(WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) & 7) as usize];
    frame(lua_state, 1.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 13, 4, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("ike_sword"), Hash40::new("sword"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        let slash = if PostureModule::lr(boma) < 0.0 { Hash40::new("ike_iaigiri_attack") } else { Hash40::new("ike_iaigiri_attack_r") };
        EFFECT_FOLLOW(agent, slash, Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, true);
        EffectModule::set_disable_render_offset_last(boma);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("sword"), 0, 7, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        if back {
            EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), 0, 8.4, 12.8, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack"), -1);
        EFFECT_DETACH_KIND(agent, Hash40::new("ike_iaigiri_attack_r"), -1);
    }
    frame(lua_state, 22.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("ike_sword"), true, true);
    }
}

unsafe extern "C" fn game_specialsstart_c5(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.706);
    frame(lua_state, 18.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_IKE_STATUS_SPECIAL_S_FLAG_CHARGE);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Neutral, "game_specialnend", 2 => game_specialnend_c2, 3 => game_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnend", 2 => game_specialnend_c2, 3 => game_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnend", 2 => effect_specialnend_c2, 3 => effect_specialnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnend", 2 => effect_specialairnend_c2, 3 => effect_specialairnend_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendmdl", 2 => game_specialnendmdl_c2, 3 => game_specialnendmdl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendmdl", 2 => game_specialnendmdl_c2, 3 => game_specialnendmdl_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnendmdl", 2 => effect_specialnendmdl_c2, 3 => effect_specialnendmdl_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnendmdl", 2 => effect_specialairnendmdl_c2, 3 => effect_specialairnendmdl_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialnendmax", 2 => game_specialnendmax_c2, 3 => game_specialnendmax_c3);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairnendmax", 2 => game_specialnendmax_c2, 3 => game_specialnendmax_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnendmax", 2 => effect_specialnendmax_c2, 3 => effect_specialnendmax_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnendmax", 2 => effect_specialairnendmax_c2, 3 => effect_specialairnendmax_c3);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnendmax", 2 => sound_specialnendmax_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnendmax", 2 => sound_specialnendmax_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnstart", 2 => effect_specialnstart_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnstart", 2 => effect_specialnstart_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialnstart", 2 => sound_specialnstart_c2);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairnstart", 2 => sound_specialnstart_c2);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialnloop", 2 => effect_specialnloop_c2, 3 => effect_specialnloop_c3);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairnloop", 2 => effect_specialairnloop_c2, 3 => effect_specialairnloop_c3);
    config::custom_acmd!(agent, Special::Side, "game_specialsstart", 3 => game_specialsstart_c3, 4 => game_specialsstart_c4, 5 => game_specialsstart_c5, 8 => game_specialsstart_c8, 9 => game_specialsstart_c9, 13 => game_specialsstart_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialairsstart", 3 => game_specialsstart_c3, 4 => game_specialsstart_c4, 5 => game_specialsstart_c5, 8 => game_specialsstart_c8, 9 => game_specialsstart_c9, 13 => game_specialsstart_c13);
    config::custom_acmd!(agent, Special::Side, "effect_specialsstart", 3 => effect_specialsstart_c3, 8 => effect_specialsstart_c8, 9 => effect_specialsstart_c9, 10 => effect_specialsstart_c10);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsstart", 3 => effect_specialsstart_c3, 8 => effect_specialsstart_c8, 9 => effect_specialsstart_c9, 10 => effect_specialairsstart_c10);
    config::custom_acmd!(agent, Special::Side, "game_specialshold", 2 => game_specialshold_c2, 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairshold", 2 => game_specialshold_c2, 3 => game_specialshold_c3, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialshold", 2 => effect_specialshold_c2, 3 => effect_specialshold_c3, 8 => effect_specialshold_c8, 9 => effect_specialshold_c9, 10 => effect_specialshold_c10, 11 => effect_specialshold_c11, 12 => effect_specialshold_c12);
    config::custom_acmd!(agent, Special::Side, "effect_specialairshold", 2 => effect_specialshold_c2, 3 => effect_specialshold_c3, 8 => effect_specialshold_c8, 9 => effect_specialshold_c9, 10 => effect_specialairshold_c10, 11 => effect_specialairshold_c11, 12 => effect_specialairshold_c12);
    config::custom_acmd!(agent, Special::Side, "game_specialsdash", 2 => game_specialsdash_c2, 3 => game_specialsdash_c3, 4 => game_specialsdash_c4, 5 => game_specialsdash_c5, 6 => game_specialsdash_c6, 8 => game_specialsdash_c8, 9 => game_specialsdash_c9, 12 => game_specialsdash_c12, 13 => game_specialsdash_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialsdash", 2 => effect_specialsdash_c2, 3 => effect_specialsdash_c3, 4 => effect_specialsdash_c4, 5 => effect_specialsdash_c5, 7 => effect_specialsdash_c7, 8 => effect_specialsdash_c8, 9 => effect_specialsdash_c9, 11 => effect_specialsdash_c11, 12 => effect_specialsdash_c12, 13 => effect_specialsdash_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialsattack", 2 => game_specialsattack_c2, 3 => game_specialsattack_c3, 7 => game_specialsattack_c7, 8 => game_specialsattack_c8, 9 => game_specialsattack_c9, 10 => game_specialsattack_c10, 11 => game_specialsattack_c11);
    config::custom_acmd!(agent, Special::Side, "game_specialsend", 2 => game_specialsend_c2, 3 => game_specialsend_c3, 4 => game_specialsend_c4, 5 => game_specialsend_c5, 7 => game_specialsend_c7, 11 => game_specialsend_c11, 12 => game_specialsend_c12, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "game_specialairsdash", 2 => game_specialairsdash_c2, 3 => game_specialsdash_c3, 4 => game_specialairsdash_c4, 5 => game_specialairsdash_c5, 6 => game_specialairsdash_c6, 8 => game_specialairsdash_c8, 9 => game_specialairsdash_c9, 12 => game_specialairsdash_c12, 13 => game_specialairsdash_c13, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsdash", 2 => effect_specialairsdash_c2, 3 => effect_specialairsdash_c3, 4 => effect_specialairsdash_c4, 5 => effect_specialairsdash_c5, 7 => effect_specialairsdash_c7, 8 => effect_specialairsdash_c8, 9 => effect_specialairsdash_c9, 11 => effect_specialairsdash_c11, 12 => effect_specialairsdash_c12, 13 => effect_specialairsdash_c13);
    config::custom_acmd!(agent, Special::Side, "game_specialairsattack", 2 => game_specialsattack_c2, 3 => game_specialairsattack_c3, 7 => game_specialairsattack_c7, 8 => game_specialairsattack_c8, 9 => game_specialairsattack_c9, 10 => game_specialairsattack_c10, 11 => game_specialairsattack_c11);
    config::custom_acmd!(agent, Special::Side, "game_specialairsend", 2 => game_specialairsend_c2, 3 => game_specialairsend_c3, 4 => game_specialairsend_c4, 5 => game_specialairsend_c5, 7 => game_specialairsend_c7, 11 => game_specialairsend_c11, 12 => game_specialairsend_c12);
    config::custom_acmd!(agent, Special::Side, "effect_specialsattack", 2 => effect_specialsattack_c2, 3 => effect_specialsattack_c3, 8 => effect_specialsattack_c8, 9 => effect_specialsattack_c9);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsattack", 2 => effect_specialsattack_c2, 3 => effect_specialsattack_c3, 8 => effect_specialsattack_c8, 9 => effect_specialsattack_c9);
    config::custom_acmd!(agent, Special::Up, "game_specialhi2", 2 => game_specialhi2_c2, 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi2", 2 => game_specialhi2_c2, 3 => game_specialhi2_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi2", 2 => effect_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi2", 2 => effect_specialhi2_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialhi3", 2 => game_specialhi3_c2);
    config::custom_acmd!(agent, Special::Up, "game_specialhi4", 2 => game_specialhi4_c2, 3 => game_specialhi4_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi4", 3 => effect_specialhi4_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwhit", 2 => effect_speciallwhit_c2, 3 => effect_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwhit", 2 => effect_specialairlwhit_c2, 3 => effect_specialairlwhit_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlw", 2 => game_speciallw_c2, 3 => game_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwhit", 2 => game_speciallwhit_c2, 3 => game_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwhit", 2 => game_speciallwhit_c2, 3 => game_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlw", 2 => effect_speciallw_c2, 3 => effect_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallw", 2 => sound_speciallw_c2, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlw", 2 => sound_speciallw_c2, 3 => sound_speciallw_c3);
    config::custom_acmd!(agent, Special::Down, "sound_speciallwhit", 2 => sound_speciallwhit_c2, 3 => sound_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Down, "sound_specialairlwhit", 2 => sound_speciallwhit_c2, 3 => sound_speciallwhit_c3);
    config::custom_acmd!(agent, Special::Side, "sound_specialsattack", 8 => sound_specialsattack_c8, 9 => sound_specialsattack_c9);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsattack", 8 => sound_specialsattack_c8, 9 => sound_specialsattack_c9);
    config::custom_acmd!(agent, Special::Side, "effect_specialsend", 4 => effect_specialsend_c4, 5 => effect_specialsend_c5, 9 => effect_specialsend_c9);
    config::custom_acmd!(agent, Special::Side, "effect_specialairsend", 4 => effect_specialairsend_c4, 5 => effect_specialairsend_c5, 9 => effect_specialairsend_c9, _ => acmd_stub);
    config::custom_acmd!(agent, Special::Side, "sound_specialsdash", 4 => sound_specialsdash_c4, 5 => sound_specialsdash_c4);
    config::custom_acmd!(agent, Special::Side, "sound_specialsend", 4 => sound_specialsend_c4, 5 => sound_specialsend_c4);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsdash", 4 => sound_specialairsdash_c4, 5 => sound_specialairsdash_c4);
    config::custom_acmd!(agent, Special::Side, "sound_specialairsend", 4 => sound_specialairsend_c4, 5 => sound_specialairsend_c4);
}
