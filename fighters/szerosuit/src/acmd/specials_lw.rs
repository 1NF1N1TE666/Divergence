// Zero Suit Samus down special scripts: Shooting Star Flip Kick (custom 2, a steeper flip and a long
// diagonal dive kick) and Low Flip (custom 3, a slow low flip with a weak kick). Kick input opens
// 5 frames earlier and kick hits end 2 frames sooner than in Smash 4, like the default.

use super::*;
use config::Special;

// rotates the flip's motion movement
unsafe fn motion_angle(boma: *mut BattleObjectModuleAccessor, angle: f32) {
    let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
    lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, angle, 1);
}

// flip start shared by ground and air: c3 is the low flip, else the steep one
unsafe fn flip_start(agent: &mut L2CAgentBase, c3: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !c3 {
        if is_excute(agent) {
            motion_angle(boma, 20.0);
        }
    }
    frame(lua_state, 1.0);
    if c3 {
        FT_MOTION_RATE(agent, 2.0);
        if is_excute(agent) {
            motion_angle(boma, -45.0);
        }
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_START_WAIT_INPUT);
    }
    frame(lua_state, 10.0);
    if c3 {
        FT_MOTION_RATE(agent, 1.0);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_KICK_ENABLE);
    }
    frame(lua_state, 15.0);
    if c3 {
        if is_excute(agent) {
            motion_angle(boma, 0.0);
        }
    }
    frame(lua_state, 17.0);
    if c3 {
        if is_excute(agent) {
            WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_REVERSE);
        }
    }
    frame(lua_state, 19.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_TREAD_ENABLE);
        if !c3 {
            motion_angle(boma, 0.0);
        }
    }
    frame(lua_state, if c3 { 22.0 } else { 27.0 });
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_WALL_JUMP_ENABLE);
    }
    if c3 {
        frame(lua_state, 36.0);
        if is_excute(agent) {
            ADD_SPEED_NO_LIMIT(agent, 0.0, 1.0);
        }
    }
    frame(lua_state, 39.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_TREAD_ENABLE);
    }
}

unsafe extern "C" fn game_speciallwstart_c2(agent: &mut L2CAgentBase) { flip_start(agent, false); }
unsafe extern "C" fn game_speciallwstart_c3(agent: &mut L2CAgentBase) { flip_start(agent, true); }

// Low Flip stomp: half power, lighter hitlag
unsafe extern "C" fn game_specialairlwflip_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 270, 50, 0, 10, 3.0, 0.0, -3.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("top"), 4.0, 361, 90, 0, 10, 4.0, 0.0, -3.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G_d, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_bury"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 2, 0, Hash40::new("top"), 4.0, 270, 50, 0, 10, 3.0, 0.0, -3.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

// Shooting Star kick: a hang, then a long backward dive with a strong clean hit
unsafe extern "C" fn game_specialairlwkick_c2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_KICK_REVERSE_ENABLE);
    }
    frame(lua_state, 7.0);
    FT_MOTION_RATE(agent, 2.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 0.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        SET_SPEED_EX(agent, -4.0, -1.7, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 4.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("kneer"), 17.0, 20, 70, 0, 70, 3.5, 4.0, 0.0, 0.0, Some(-4.0), Some(0.0), Some(0.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("kneer"), 17.0, 20, 70, 0, 70, 4.8, -3.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 2.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("kneer"), 14.0, 30, 65, 0, 60, 3.5, 4.0, 0.0, 0.0, Some(-4.0), Some(0.0), Some(0.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 1, 0, Hash40::new("kneer"), 14.0, 30, 65, 0, 60, 4.8, -3.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 3.0, 0.0);
    }
    frame(lua_state, 14.5);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 1.2, 0.0);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_INSTANCE_WORK_ID_FLAG_TO_SPECIAL_LANDING);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 40.0);
    FT_MOTION_RATE(agent, 0.5);
    frame(lua_state, 46.0);
    FT_MOTION_RATE(agent, 1.0);
}

// Low Flip kick: a small hop, then a weak upward kick
unsafe extern "C" fn game_specialairlwkick_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    FT_MOTION_RATE(agent, 0.8);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 0.0, 0.2);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_KICK_REVERSE_ENABLE);
    }
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 9.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("kneer"), 8.0, 60, 65, 0, 80, 4.1, 10.0, 0.0, 0.0, Some(-1.0), Some(0.0), Some(0.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 2, 0, Hash40::new("kneer"), 8.0, 60, 65, 0, 80, 8.0, 3.6, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        ATTACK(agent, 1, 0, Hash40::new("kneer"), 6.0, 60, 60, 0, 80, 4.1, 10.0, 0.0, 0.0, Some(-1.0), Some(0.0), Some(0.0), 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        ATTACK(agent, 2, 0, Hash40::new("kneer"), 6.0, 60, 60, 0, 80, 8.0, 3.6, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_B, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 17.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_SZEROSUIT_INSTANCE_WORK_ID_FLAG_TO_SPECIAL_LANDING);
    }
}

// Shooting Star kick landing: slides out of the dive, long lag
unsafe extern "C" fn game_speciallwkicklanding_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        REVERSE_LR(agent);
        sv_kinetic_energy!(set_limit_speed, agent, FIGHTER_KINETIC_ENERGY_ID_STOP, 1.4, 0.0);
    }
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 1.2);
}

// Low Flip kick landing: slower first half
unsafe extern "C" fn game_speciallwkicklanding_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        REVERSE_LR(agent);
    }
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 15.0);
    FT_MOTION_RATE(agent, 1.2);
}

// Low Flip plain landing: slower first frames
unsafe extern "C" fn game_speciallwlanding_c3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        REVERSE_LR(agent);
        WorkModule::off_flag(boma, *FIGHTER_SZEROSUIT_STATUS_SPECIAL_LW_FLAG_TREAD_ENABLE);
    }
    FT_MOTION_RATE(agent, 1.5);
    frame(lua_state, 6.0);
    FT_MOTION_RATE(agent, 1.2);
}

// one deep blue afterimage of the Low Flip
unsafe fn flip_body(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szerosuit_flipjump_deep"), Hash40::new("hip"), -2, 0.4, 0, 0, 0, -106, 1, true);
    }
}

// Low Flip start effect: Sm4sh's glow cycle (quick first beat, then three slow ones), deep blue afterimages
unsafe extern "C" fn effect_speciallwstart_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_v"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT(agent, Hash40::new("sys_sp_flash"), Hash40::new("top"), 0, 5, 0, 0, 0, 0, 0.75, 0, 0, 0, 0, 0, 0, true);
        FLASH(agent, 0.502, 1, 1, 0.471);
    }
    wait(lua_state, 1.0);
    flip_body(agent);
    wait(lua_state, 2.0);
    flip_body(agent);
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 3, 0.314, 0.314, 0.314, 0.235);
    }
    wait(lua_state, 1.0);
    flip_body(agent);
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 3, 0.314, 0.314, 0.314, 0);
    }
    wait(lua_state, 1.0);
    flip_body(agent);
    wait(lua_state, 1.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 4, 0.502, 1, 1, 0.235);
    }
    wait(lua_state, 1.0);
    flip_body(agent);
    wait(lua_state, 2.0);
    for _ in 0..3 {
        if is_excute(agent) {
            FLASH(agent, 0.502, 1, 1, 0.471);
        }
        wait(lua_state, 2.0);
        flip_body(agent);
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 3, 0.314, 0.314, 0.314, 0.235);
        }
        wait(lua_state, 2.0);
        flip_body(agent);
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 3, 0.314, 0.314, 0.314, 0);
        }
        wait(lua_state, 2.0);
        flip_body(agent);
        wait(lua_state, 2.0);
        if is_excute(agent) {
            FLASH_FRM(agent, 4, 0.502, 1, 1, 0.235);
        }
        wait(lua_state, 2.0);
        flip_body(agent);
        wait(lua_state, 2.0);
    }
    if is_excute(agent) {
        FLASH(agent, 0.502, 1, 1, 0.471);
    }
    wait(lua_state, 1.0);
    flip_body(agent);
    wait(lua_state, 2.0);
    if is_excute(agent) {
        FLASH_FRM(agent, 15, 0.314, 0.314, 0.314, 0);
    }
    wait(lua_state, 5.0);
    if is_excute(agent) {
        COL_NORMAL(agent);
    }
}

// Shooting Star kick effect: the default kick lines plus a speed trail through the dive
unsafe extern "C" fn effect_specialairlwkick_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 7.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_flip_line"), Hash40::new("top"), 1, -3.5, -9, 130, 0, 10, 0.8, true);
    }
    for f in [7.0, 8.0, 9.0, 10.0, 11.0, 12.0] {
        frame(lua_state, f);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, 0, -30, 0, 0, 0.8, true);
            LAST_EFFECT_SET_COLOR(agent, 0.25, 0.85, 1.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
        if f == 8.0 {
            if is_excute(agent) {
                EFFECT_FOLLOW(agent, Hash40::new("szero_smash_line"), Hash40::new("toer"), 0, 0, 0, -115, 0, -10, 0.7, true);
            }
        }
    }
    frame(lua_state, 13.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, false);
    }
    frame(lua_state, 14.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_smash_line"), false, false);
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Down, "game_speciallwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwstart", 2 => game_speciallwstart_c2, 3 => game_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwflip", 3 => game_specialairlwflip_c3);
    config::custom_acmd!(agent, Special::Down, "game_specialairlwkick", 2 => game_specialairlwkick_c2, 3 => game_specialairlwkick_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwkicklanding", 2 => game_speciallwkicklanding_c2, 3 => game_speciallwkicklanding_c3);
    config::custom_acmd!(agent, Special::Down, "game_speciallwlanding", 3 => game_speciallwlanding_c3);
    config::custom_acmd!(agent, Special::Down, "effect_speciallwstart", 3 => effect_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwstart", 3 => effect_speciallwstart_c3);
    config::custom_acmd!(agent, Special::Down, "effect_specialairlwkick", 2 => effect_specialairlwkick_c2);
}
