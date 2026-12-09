// Villager's watering can water: ACMD scripts for the custom versions.

use super::*;
use config::Special;

// the water's pushing windbox
unsafe fn water_box(agent: &mut L2CAgentBase, angle: u64, kbg: i32, fkb: i32, size: f32) {
    ATTACK(agent, 0, 0, Hash40::new("top"), 0.0, angle, kbg, fkb, 0, size, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, true, false, true, true, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_water"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_OBJECT);
}

// Flow, custom 2: hitboxes and timing.
unsafe extern "C" fn game_flow_c2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        water_box(agent, 55, 80, 25, 2.9);
    }
}

// Flow, custom 3: hitboxes and timing.
unsafe extern "C" fn game_flow_c3(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        water_box(agent, 50, 100, 21, 3.8);
    }
}

// Flow, custom 3: effects.
unsafe extern "C" fn effect_flow_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if WorkModule::is_flag(boma, *WEAPON_MURABITO_SPRINKLING_WATER_INSTANCE_WORK_ID_FLAG_EFFECT_REQUEST) {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("murabito_water"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, true);
        }
    }
}

// installs this file's scripts
pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_flow", 2 => game_flow_c2, 3 => game_flow_c3);
    config::custom_acmd!(agent, Special::Down, "effect_flow", 3 => effect_flow_c3);
}
