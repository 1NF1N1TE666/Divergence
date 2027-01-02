use super::*;

unsafe extern "C" fn game_fly_impact(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.3, 361, 100, 8, 0, 1.1, 0.0, 0.0, 0.8, Some(0.0), Some(0.0), Some(4.0), 0.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_blaster_throw_down"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    wait(agent.lua_state_agent, 5.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 4.0);
    }
    wait(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 3.0);
    }
    wait(agent.lua_state_agent, 8.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 2.0);
    }
}

unsafe extern "C" fn game_fly_charge(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.5, 60, 92, 0, 40, 4.5, 0.0, 0.0, 0.8, Some(0.0), Some(0.0), Some(1.2), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
}

unsafe extern "C" fn effect_fly_charge(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_charge_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            EFFECT_OFF_KIND(agent, Hash40::new("fox_blaster_bullet"), true, true);
        }
        wait(agent.lua_state_agent, 1.0);
    }
}

unsafe extern "C" fn game_fly_explosive(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 0, 100, 20, 0, 2.0, 0.0, 0.0, 0.8, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 2, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    frame(agent.lua_state_agent, 10.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(agent.lua_state_agent, 18.0);
    if is_excute(agent) {
        KineticModule::clear_speed_all(boma);
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.0, 361, 100, 20, 0, 7.0, 0.0, 0.0, 0.0, None, None, None, 0.8, 0.8, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 6, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
    }
    wait(agent.lua_state_agent, 19.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 45, 25, 0, 55, 10.0, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe fn effect_here(agent: &mut L2CAgentBase, effect: &str, scale: f32) -> u32 {
    let boma = agent.module_accessor;
    let pos = *PostureModule::pos(boma);
    EffectModule::req(boma, Hash40::new(effect), &pos, &Vector3f::zero(), scale, 0, -1, false, 0) as u32
}

unsafe extern "C" fn effect_fly_explosive(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FLW_POS(agent, Hash40::new("fox_blast_ball"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, true);
    }
    for i in 0..9 {
        if is_excute(agent) {
            if i < 2 {
                EFFECT_OFF_KIND(agent, Hash40::new("fox_blaster_bullet"), true, true);
            }
            effect_here(agent, "fox_bolt_trail", 1.2);
        }
        wait(agent.lua_state_agent, 2.0);
    }
    frame(agent.lua_state_agent, 18.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_blast_ball"), false, true);
        EFFECT_FLW_POS(agent, Hash40::new("fox_blast_ball"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.7, true);
    }
    for _ in 0..3 {
        if is_excute(agent) {
            effect_here(agent, "fox_blast_spike", 0.7);
            effect_here(agent, "fox_blast_spark", 1.0);
        }
        wait(agent.lua_state_agent, 6.0);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("fox_blast_ball"), false, true);
        effect_here(agent, "fox_blast_bomb", 1.0);
        effect_here(agent, "fox_blast_burst", 1.3);
        let handle = effect_here(agent, "sys_attack_impact", 2.0);
        if handle != 0 {
            EffectModule::set_rgb(agent.module_accessor, handle, 0.3, 1.0, 0.85);
        }
        effect_here(agent, "sys_attack_impact", 1.3);
    }
    wait(agent.lua_state_agent, 1.0);
    if is_excute(agent) {
        effect_here(agent, "fox_blast_spark", 1.4);
        effect_here(agent, "fox_blast_spike", 0.5);
    }
}

unsafe extern "C" fn sound_fly_explosive(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        agent.clear_lua_stack();
        agent.push_lua_stack(&mut L2CValue::new_int(hash40("se_fox_special_n01")));
        smash::app::sv_animcmd::SET_TAKEOUT_SE(agent.lua_state_agent);
    }
    frame(agent.lua_state_agent, 38.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_common_electric_hit_l"));
    }
}

unsafe extern "C" fn game_fly_burst(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 2.0, 361, 0, 0, 0, 1.44, 0.0, 0.0, 0.8, Some(0.0), Some(0.0), Some(9.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 0, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_blaster_throw_down"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(boma);
    }
    wait(agent.lua_state_agent, 2.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 1.3);
    }
    wait(agent.lua_state_agent, 3.0);
    if is_excute(agent) {
        ATK_POWER(agent, 0, 0.7);
    }
}

unsafe extern "C" fn effect_fly_burst(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("fox_blaster_bullet"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.8, true);
        EFFECT_FLW_POS(agent, Hash40::new("fox_bolt_spark"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.0, true);
    }
}

pub fn install() {
    let agent = &mut config::agent("fox_blaster_bullet_impact");
    agent.acmd("game_fly", game_fly_impact, Priority::High);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_charge");
    agent.acmd("game_fly", game_fly_charge, Priority::High);
    agent.acmd("effect_fly", effect_fly_charge, Priority::High);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_explosive");
    agent.acmd("game_fly", game_fly_explosive, Priority::High);
    agent.acmd("effect_fly", effect_fly_explosive, Priority::High);
    agent.acmd("sound_fly", sound_fly_explosive, Priority::High);
    agent.install();

    let agent = &mut config::agent("fox_blaster_bullet_burst");
    agent.acmd("game_fly", game_fly_burst, Priority::High);
    agent.acmd("effect_fly", effect_fly_burst, Priority::High);
    agent.install();
}
