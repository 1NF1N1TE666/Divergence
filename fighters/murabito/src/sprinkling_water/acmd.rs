use super::*;

unsafe extern "C" fn game_flow_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 55, 80, 25, 0, 2.9, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn game_flow_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, 50, 100, 21, 0, 3.8, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
    }
}

unsafe extern "C" fn effect_flow_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *WEAPON_MURABITO_SPRINKLING_WATER_INSTANCE_WORK_ID_FLAG_EFFECT_REQUEST) {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("murabito_water"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, true);
        }
    }
}

pub fn install() {
    let agent = &mut config::agent("murabito_sprinkling_water_c2");
    agent.acmd("game_flow", game_flow_c2, Priority::High);
    agent.install();

    let agent = &mut config::agent("murabito_sprinkling_water_c3");
    agent.acmd("game_flow", game_flow_c3, Priority::High);
    agent.acmd("effect_flow", effect_flow_c3, Priority::High);
    agent.install();
}
