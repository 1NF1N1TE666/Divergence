// Zero Suit Samus up special scripts: Impact Kick (custom 2, launcher kick then a strong spin kick)
// and Lateral Kick (custom 3, a forward-angled Boost Kick). Hits after the multihits sit 4 frames
// earlier than in Smash 4, like the default, to match Ultimate's shorter animation.

use super::*;
use config::Special;

// kick hitbox in Ultimate's default argument shape
unsafe fn kick(agent: &mut L2CAgentBase, id: u64, part: u64, dmg: f32, ang: u64, kbg: i32, fkb: i32, bkb: i32, size: f32, y: f32, z: f32, end: Option<(f32, f32)>, hitlag: f32, sdi: f32, rehit: i32, rush: bool) {
    let (x2, y2, z2) = match end { Some((a, b)) => (Some(0.0), Some(a), Some(b)), None => (None, None, None) };
    let lr = if rush { *ATTACK_LR_CHECK_F } else { *ATTACK_LR_CHECK_POS };
    let attr = if rush { Hash40::new("collision_attr_rush") } else { Hash40::new("collision_attr_normal") };
    let level = if rush { *ATTACK_SOUND_LEVEL_M } else { *ATTACK_SOUND_LEVEL_L };
    ATTACK(agent, id, part, Hash40::new("top"), dmg, ang, kbg, fkb, bkb, size, 0.0, y, z, x2, y2, z2, hitlag, sdi, *ATTACK_SETOFF_KIND_ON, lr, false, 0, 0.0, rehit, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, attr, level, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
}

// Impact Kick: slow launcher kick, a hang, then a strong spin kick
unsafe fn impact_kick(agent: &mut L2CAgentBase, air: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        SET_SPEED_EX(agent, 0.0, 1.0, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    }
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 5.667);
    frame(lua_state, 5.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_REVERSE_LR);
        SA_SET(agent, *SITUATION_KIND_AIR);
        WorkModule::on_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_MOVE_TRANS);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 368, 100, 0, 0, 5.4, 0.0, 9.0, 6.0, None, None, None, 0.5, 0.2, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK);
        // 368 carries the foe to this spot (from her launcher position) over 22 frames, arriving as the spin kick lands
        let target = if air { Vector2f{x: 16.5, y: 58.0} } else { Vector2f{x: 17.0, y: 66.0} };
        AttackModule::set_vec_target_pos(boma, 0, Hash40::new("top"), &target, 22, false);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 10.0);
    FT_MOTION_RATE(agent, 0.3);
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 0.5);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 24.0);
    FT_MOTION_RATE(agent, 3.0);
    frame(lua_state, 26.0);
    if is_excute(agent) {
    }
    frame(lua_state, 28.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 32.0);
    if is_excute(agent) {
        kick(agent, 0, 0, 14.0, 70, if air { 66 } else { 75 }, 0, 80, 7.3, 12.5, 12.0, Some((11.0, 5.0)), 2.5, 0.0, 0, false);
    }
    wait(lua_state, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 42.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_MOVE_TRANS);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

// Lateral Kick: Boost Kick tilted forward, a sweep, then a low launch kick
unsafe fn lateral_kick(agent: &mut L2CAgentBase, air: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 4.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        SA_SET(agent, *SITUATION_KIND_AIR);
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, -22.0, 1);
        kick(agent, 0, 0, 5.0, 70, 100, if air { 113 } else { 130 }, 0, 4.5, 8.0, 5.0, None, 1.0, 0.5, 0, false);
        if air {
            kick(agent, 1, 0, 5.0, 75, 100, 113, 0, 4.0, 8.0, 11.0, None, 1.0, 0.5, 0, false);
        }
        WorkModule::on_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_REVERSE_LR);
        WorkModule::on_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_MOVE_TRANS);
    }
    wait(lua_state, 1.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 0.8);
    frame(lua_state, 10.0);
    if is_excute(agent) {
        kick(agent, 0, 0, 1.3, 367, 100, 55, 0, 7.0, 14.0, 6.5, None, 1.0, 0.0, 4, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS);
    }
    frame(lua_state, 20.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        kick(agent, 0, 1, 1.3, 367, 100, 50, 0, 7.0, 14.0, 6.5, None, 1.0, 0.0, 4, true);
    }
    frame(lua_state, 23.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION) as *mut app::FighterKineticEnergyMotion;
        lua_bind::FighterKineticEnergyMotion::set_angle_whole(energy, 0.0, 1);
    }
    frame(lua_state, 26.0);
    if is_excute(agent) {
        kick(agent, 0, 2, 1.3, 30, 100, 53, 0, 7.0, 12.0, 8.5, None, 0.0, 0.0, 0, true);
    }
    frame(lua_state, 27.0);
    FT_MOTION_RATE(agent, 3.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        ADD_SPEED_NO_LIMIT(agent, 0.3, -0.2);
    }
    frame(lua_state, 29.0);
    FT_MOTION_RATE(agent, 2.0);
    frame(lua_state, 30.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, 4.5, 1.5);
    }
    frame(lua_state, 32.0);
    FT_MOTION_RATE(agent, 1.0);
    if is_excute(agent) {
        kick(agent, 0, 0, 5.0, 30, if air { 141 } else { 160 }, 0, 50, 7.5, 12.5, 11.0, Some((12.0, 8.0)), 2.5, 0.0, 0, false);
    }
    frame(lua_state, 33.0);
    FT_MOTION_RATE(agent, 4.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, -2.0, 0.0);
    }
    frame(lua_state, 34.0);
    FT_MOTION_RATE(agent, 1.0);
    frame(lua_state, 36.0);
    if is_excute(agent) {
        ADD_SPEED_NO_LIMIT(agent, -1.5, -1.0);
        AttackModule::clear_all(boma);
    }
    frame(lua_state, 42.0);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_STATUS_SUPER_JUMP_PUNCH_FLAG_MOVE_TRANS);
    }
    frame(lua_state, 46.0);
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn game_specialhi_c2(agent: &mut L2CAgentBase) { impact_kick(agent, false); }
unsafe extern "C" fn game_specialairhi_c2(agent: &mut L2CAgentBase) { impact_kick(agent, true); }
unsafe extern "C" fn game_specialhi_c3(agent: &mut L2CAgentBase) { lateral_kick(agent, false); }
unsafe extern "C" fn game_specialairhi_c3(agent: &mut L2CAgentBase) { lateral_kick(agent, true); }

// Impact Kick effects: foot fire at the windup, big spin kick trail
unsafe fn impact_kick_effect(agent: &mut L2CAgentBase, air: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !air && is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_smash_fire_02"), Hash40::new("toel"), 0, -0.7, 0, 0, 0, 0, 0.6, true);
        EFFECT_FOLLOW(agent, Hash40::new("szero_smash_fire_02"), Hash40::new("toer"), 0, -0.7, 0, 0, 0, 0, 0.6, true);
        EFFECT_FLW_POS(agent, Hash40::new("szero_boost_line_02"), Hash40::new("toer"), 0, -0.7, 0, 90, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_boost_kick_a"), Hash40::new("top"), -3, 9, -4, -21, -31, 24.7, 1.5, true);
        EFFECT(agent, Hash40::new("sys_attack_impact"), Hash40::new("toer"), 0, 0, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_boost_line_02"), false, false);
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_boost_kick_a"), false, false);
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_smash_fire_02"), false, false);
    }
}

// Lateral Kick effects: default Boost Kick effects plus speed lines on both rushes
unsafe fn lateral_kick_effect(agent: &mut L2CAgentBase, air: bool) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !air && is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_crown"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_smash_fire_02"), Hash40::new("toel"), 0, -0.7, 0, 0, 0, 0, 0.6, true);
        EFFECT_FLW_POS(agent, Hash40::new("szero_boost_line_02"), Hash40::new("toer"), 0, -0.7, 0, 90, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    for f in [9.0, 12.0, 15.0, 18.0, 21.0] {
        frame(lua_state, f);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 5, 0, 130, 0, 0, 0.8, true);
            LAST_EFFECT_SET_COLOR(agent, 0.25, 0.85, 1.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
    }
    frame(lua_state, 21.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_boost_line_02"), false, false);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_smash_fire_02"), Hash40::new("toer"), 0, -0.7, 0, 0, 0, 0, 0.6, true);
        EFFECT_FLW_POS(agent, Hash40::new("szero_boost_line_02"), Hash40::new("toer"), 0, -0.7, 0, 90, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(boma);
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("szero_boost_kick_a"), Hash40::new("top"), -3, 9, -2, -21, -31, 24.7, 1, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 160, 0, 0, 0.8, true);
        LAST_EFFECT_SET_COLOR(agent, 0.25, 0.85, 1.0);
        LAST_EFFECT_SET_ALPHA(agent, 0.8);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_boost_line_02"), false, false);
    }
    for f in [34.0, 37.0] {
        frame(lua_state, f);
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 10, 0, 160, 0, 0, 0.8, true);
            LAST_EFFECT_SET_COLOR(agent, 0.25, 0.85, 1.0);
            LAST_EFFECT_SET_ALPHA(agent, 0.8);
        }
    }
    frame(lua_state, 54.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("szero_smash_fire_02"), false, false);
    }
}

unsafe extern "C" fn effect_specialhi_c2(agent: &mut L2CAgentBase) { impact_kick_effect(agent, false); }
unsafe extern "C" fn effect_specialairhi_c2(agent: &mut L2CAgentBase) { impact_kick_effect(agent, true); }
unsafe extern "C" fn effect_specialhi_c3(agent: &mut L2CAgentBase) { lateral_kick_effect(agent, false); }
unsafe extern "C" fn effect_specialairhi_c3(agent: &mut L2CAgentBase) { lateral_kick_effect(agent, true); }

// Impact Kick sounds: default boost sounds retimed to the slower kick
unsafe extern "C" fn sound_specialhi_c2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_dash_start"));
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_h01"));
    }
    frame(lua_state, 30.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_h02"));
    }
}

// Lateral Kick sounds: default boost sounds, kick sound 2 frames before the last kick
unsafe extern "C" fn sound_specialhi_c3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_h01"));
    }
    frame(lua_state, 31.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_szerosuit_special_h02"));
    }
}

pub fn install(agent: &mut Agent) {
    config::custom_acmd!(agent, Special::Up, "game_specialhi", 2 => game_specialhi_c2, 3 => game_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "game_specialairhi", 2 => game_specialairhi_c2, 3 => game_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialhi", 2 => effect_specialhi_c2, 3 => effect_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "effect_specialairhi", 2 => effect_specialairhi_c2, 3 => effect_specialairhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialhi", 2 => sound_specialhi_c2, 3 => sound_specialhi_c3);
    config::custom_acmd!(agent, Special::Up, "sound_specialairhi", 2 => sound_specialhi_c2, 3 => sound_specialhi_c3);
}
