use super::*;
use config::Special;
use super::super::status::special_s;

unsafe extern "C" fn game_speciallwreflect_s1(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        if StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR {
            let speed_y = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            KineticModule::mul_speed(boma, &Vector3f { x: 0.6, y: 1.0, z: 1.0 }, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
            sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, speed_y * 0.7 + 0.7);
        }
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 25, 70, 0, 10, 6.0, 0.0, 12.0, 7.0, Some(0.0), Some(16.0), Some(7.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 15, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
    }
    frame(lua_state, 9.0);
    FT_MOTION_RATE(agent, 1.30556);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
        special_s::make_board(boma);
    }
    frame(lua_state, 45.0);
    FT_MOTION_RATE(agent, 1.0);
}

unsafe extern "C" fn effect_speciallwreflect_s1(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 22, 3, 0, -90, 0, 1, 0, 0, 0, 0, 0, 0, true, 0.7);
    }
    frame(lua_state, 11.0);
    if PostureModule::lr(boma) < 0.0 {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("palutena_counter_attack"), Hash40::new("shield"), 0, 0, -1, -15, 0, 0, 1, true);
        }
    } else {
        if is_excute(agent) {
            EFFECT_FOLLOW(agent, Hash40::new("palutena_counter_attack"), Hash40::new("shield"), 0, 0, -1, 15, 0, 0, 1, true);
        }
    }
}

unsafe extern "C" fn sound_speciallwreflect_s1(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 5.0);
    if is_excute(agent) {
        PLAY_SEQUENCE(agent, Hash40::new("seq_palutena_rnd_special_l02"));
    }
}

unsafe extern "C" fn expression_speciallwreflect_s1(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_nohitm"), 0, false, 0x50000000);
    }
}

macro_rules! reflect_scripts {
    ($agent:expr, $($name:literal => $barrier:ident, $vanilla:literal),+) => {$({
        unsafe extern "C" fn script(agent: &mut L2CAgentBase) {
            if special_s::in_barrier(agent.module_accessor) {
                $barrier(agent);
            } else {
                if $name.starts_with("game") {
                    special_s::forget_board(agent.module_accessor);
                }
                if $vanilla {
                    config::vanilla_acmd(agent, $name);
                }
            }
        }
        $agent.acmd($name, script, Priority::High);
    })+};
}

unsafe extern "C" fn game_specialhi2(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
}

unsafe extern "C" fn effect_specialhi2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_landing_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), -1, 22, 1, 0, -70, 0, 1, true, 0.7);
        EFFECT_FOLLOW(agent, Hash40::new("palutena_final_gliderjump"), Hash40::new("footr"), 0, 0, 0, 114, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_specialairhi2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("palutena_final_gliderjump"), Hash40::new("footr"), 0, 0, 0, 114, 0, 0, 1, true);
    }
    frame(lua_state, 5.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), -1, 22, 1, 0, -70, 0, 1, true, 0.7);
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), -1, 22, 1, 0, -70, 0, 1, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 0.5);
    }
}

unsafe extern "C" fn sound_specialhi2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_palutena_special_h3_01"));
        super::super::sm4sh_voice(agent, super::super::VOICE_HI2);
    }
    frame(lua_state, 29.0);
    if is_excute(agent) {
        PLAY_STATUS(agent, Hash40::new("se_palutena_special_h3_02"));
    }
}

unsafe extern "C" fn effect_specialhi3start(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 21, 3, 0, -110, 0, 1, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 1.5);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 9.0);
    if is_excute(agent) {
        LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn effect_specialairhi3start(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 21, 3, 0, -110, 0, 1, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 1.5);
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn game_specialhi3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 54, 99, 0, 70, 12.0, 0.0, 4.0, 2.8, Some(0.0), Some(4.0), Some(-2.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn game_specialairhi3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        notify_event_msc_cmd!(agent, Hash40::new_raw(0x2127e37c07), *GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES);
    }
    frame(lua_state, 1.0);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 270, 100, 0, 10, 7.0, 0.0, -3.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 66, 97, 0, 70, 10.0, 0.0, 1.0, 2.0, Some(0.0), Some(1.0), Some(-2.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_BOMB);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        AttackModule::clear_all(boma);
    }
}

unsafe extern "C" fn effect_specialhi3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_bomb_a"), Hash40::new("top"), 0, 5, 0, 0, 90, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("palutena_gliderjump_blue"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.4, true);
        EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
        EFFECT_FOLLOW(agent, Hash40::new("sys_flyroll_smoke"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 1.3, true);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_flyroll_smoke"), false, false);
    }
}

unsafe extern "C" fn sound_specialhi3start(agent: &mut L2CAgentBase) {
}

unsafe extern "C" fn sound_specialhi3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 2.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_palutena_special_h2_01"));
        super::super::sm4sh_voice(agent, super::super::VOICE_HI3);
    }
}

unsafe extern "C" fn game_speciallw(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if !config::has_customs(boma) {
        config::vanilla_acmd(agent, "game_speciallw");
        return;
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 6.8, 6.8);
    }
    frame(lua_state, 7.0);
    if is_excute(agent) {
        WorkModule::on_flag(boma, *FIGHTER_PALUTENA_STATUS_SPECIAL_LW_FLAG_SHIELD);
    }
    frame(lua_state, 35.0);
    FT_MOTION_RATE(agent, 0.9);
    if is_excute(agent) {
        WorkModule::off_flag(boma, *FIGHTER_PALUTENA_STATUS_SPECIAL_LW_FLAG_SHIELD);
        FighterAreaModuleImpl::enable_fix_jostle_area(boma, 3.0, 3.2);
    }
}

unsafe extern "C" fn game_speciallw2(agent: &mut L2CAgentBase) {
    FT_MOTION_RATE(agent, 0.5);
}

unsafe extern "C" fn effect_speciallw2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        EFFECT_FOLLOW(agent, Hash40::new("palutena_wand_light_trace"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
        EffectModule::enable_sync_init_pos_last(agent.module_accessor);
    }
    frame(lua_state, 2.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        EFFECT_FOLLOW(agent, Hash40::new("sys_spirits_up"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, true);
        LAST_EFFECT_SET_COLOR(agent, 0.35, 0.9, 1.0);
    }
    frame(lua_state, 3.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 1, 22, -1, 0, -80, 0, 1, true, 0.7);
    }
    frame(lua_state, 8.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 16.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_escape_twinkle"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.8, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 20.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 24.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 28.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_escape_twinkle"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.8, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 32.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 36.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("palutena_star_gold"), Hash40::new("top"), 0, 11, 0, 0, 0, 0, 0.9, 0, 16, 18, 0, 0, 0, true);
    }
    frame(lua_state, 40.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("palutena_wand_light_trace"), false, false);
    }
    frame(lua_state, 62.0);
    if is_excute(agent) {
        EFFECT_OFF_KIND(agent, Hash40::new("sys_spirits_up"), false, false);
    }
}

unsafe extern "C" fn sound_speciallw2(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 1.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_palutena_special_l2_01"));
        super::super::sm4sh_voice(agent, super::super::VOICE_LW2);
    }
}

unsafe extern "C" fn expression_speciallw2(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, 0x50000000);
    }
}

unsafe extern "C" fn game_speciallw3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    FT_MOTION_RATE(agent, 1.2);
    if is_excute(agent) {
        HitModule::set_whole(boma, HitStatus(*HIT_STATUS_XLU), 0);
    }
    frame(lua_state, 12.0);
    if is_excute(agent) {
        ArticleModule::generate_article(boma, super::super::firework::GENERATE, false, -1);
        HitModule::set_whole(boma, HitStatus(*HIT_STATUS_NORMAL), 0);
    }
}

unsafe extern "C" fn effect_speciallw3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 10.0);
    if is_excute(agent) {
        EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(lua_state, 15.0);
    if is_excute(agent) {
        EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 2, 22, -1, 0, -90, 0, 1, true, 0.7);
        LAST_EFFECT_SET_RATE(agent, 0.5);
    }
}

unsafe extern "C" fn sound_speciallw3(agent: &mut L2CAgentBase) {
    let lua_state = agent.lua_state_agent;
    frame(lua_state, 12.0);
    if is_excute(agent) {
        PLAY_SE(agent, Hash40::new("se_palutena_special_l3_01"));
        super::super::sm4sh_voice(agent, super::super::VOICE_LW3);
    }
}

unsafe extern "C" fn expression_speciallw3(agent: &mut L2CAgentBase) {
    let boma = agent.boma();
    let lua_state = agent.lua_state_agent;
    if is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    frame(lua_state, 10.0);
    if is_excute(agent) {
        ControlModule::set_rumble(boma, Hash40::new("rbkind_nohits"), 0, false, 0x50000000);
    }
}

unsafe extern "C" fn game_specialn3(agent: &mut L2CAgentBase) {
    let rehit = VarModule::get_int(agent.battle_object, vars::palutena::tuning::REHIT);
    if is_excute(agent) {
        ATTACK(agent, 0, 0, Hash40::new("top"), 1.2, 24, 98, 9, 0, 25.0, 0.0, 45.0, 0.0, Some(0.0), Some(23.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, rehit, false, true, true, false, false, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        ATTACK(agent, 1, 0, Hash40::new("top"), 1.2, 24, 98, 5, 0, 25.0, 0.0, 70.0, 0.0, Some(0.0), Some(15.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, rehit, false, true, true, false, false, *COLLISION_SITUATION_MASK_A, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
        ATTACK(agent, 2, 0, Hash40::new("top"), 1.2, 24, 98, 19, 0, 25.0, 0.0, 45.0, 0.0, Some(0.0), Some(23.0), Some(0.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, rehit, false, true, true, false, false, *COLLISION_SITUATION_MASK_G, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_BOMB);
    }
}

unsafe extern "C" fn game_specialn3end(agent: &mut L2CAgentBase) {
    if is_excute(agent) {
        AttackModule::clear_all(agent.boma());
    }
}

pub fn install(agent: &mut Agent) {
    agent.acmd("game_specialn3", game_specialn3, Priority::Low);
    agent.acmd("game_specialairn3", game_specialn3, Priority::Low);
    agent.acmd("game_specialn3end", game_specialn3end, Priority::Low);
    agent.acmd("game_specialairn3end", game_specialn3end, Priority::Low);
    agent.acmd("game_specialhi2", game_specialhi2, Priority::Low);
    agent.acmd("game_specialairhi2", game_specialhi2, Priority::Low);
    agent.acmd("effect_specialhi2", effect_specialhi2, Priority::Low);
    agent.acmd("effect_specialairhi2", effect_specialairhi2, Priority::Low);
    agent.acmd("sound_specialhi2", sound_specialhi2, Priority::Low);
    agent.acmd("sound_specialairhi2", sound_specialhi2, Priority::Low);
    agent.acmd("effect_specialhi3start", effect_specialhi3start, Priority::Low);
    agent.acmd("effect_specialairhi3start", effect_specialairhi3start, Priority::Low);
    agent.acmd("sound_specialhi3start", sound_specialhi3start, Priority::Low);
    agent.acmd("sound_specialairhi3start", sound_specialhi3start, Priority::Low);
    agent.acmd("game_specialhi3", game_specialhi3, Priority::Low);
    agent.acmd("game_specialairhi3", game_specialairhi3, Priority::Low);
    agent.acmd("effect_specialhi3", effect_specialhi3, Priority::Low);
    agent.acmd("effect_specialairhi3", effect_specialhi3, Priority::Low);
    agent.acmd("sound_specialhi3", sound_specialhi3, Priority::Low);
    agent.acmd("sound_specialairhi3", sound_specialhi3, Priority::Low);
    agent.acmd("game_speciallw", game_speciallw, Priority::High);
    agent.acmd("game_specialairlw", game_speciallw, Priority::High);
    agent.acmd("game_speciallw2", game_speciallw2, Priority::Low);
    agent.acmd("game_specialairlw2", game_speciallw2, Priority::Low);
    agent.acmd("effect_speciallw2", effect_speciallw2, Priority::Low);
    agent.acmd("effect_specialairlw2", effect_speciallw2, Priority::Low);
    agent.acmd("sound_speciallw2", sound_speciallw2, Priority::Low);
    agent.acmd("sound_specialairlw2", sound_speciallw2, Priority::Low);
    agent.acmd("expression_speciallw2", expression_speciallw2, Priority::Low);
    agent.acmd("expression_specialairlw2", expression_speciallw2, Priority::Low);
    agent.acmd("game_speciallw3", game_speciallw3, Priority::Low);
    agent.acmd("game_specialairlw3", game_speciallw3, Priority::Low);
    agent.acmd("effect_speciallw3", effect_speciallw3, Priority::Low);
    agent.acmd("effect_specialairlw3", effect_speciallw3, Priority::Low);
    agent.acmd("sound_speciallw3", sound_speciallw3, Priority::Low);
    agent.acmd("sound_specialairlw3", sound_speciallw3, Priority::Low);
    agent.acmd("expression_speciallw3", expression_speciallw3, Priority::Low);
    agent.acmd("expression_specialairlw3", expression_speciallw3, Priority::Low);
    config::custom_acmd!(agent, Special::Neutral, "game_specialn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "expression_specialn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "game_specialairn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "effect_specialairn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "sound_specialairn", 3 => acmd_stub);
    config::custom_acmd!(agent, Special::Neutral, "expression_specialairn", 3 => acmd_stub);
    reflect_scripts!(agent,
        "game_speciallwreflect" => game_speciallwreflect_s1, true,
        "game_specialairlwreflect" => game_speciallwreflect_s1, true,
        "effect_speciallwreflect" => effect_speciallwreflect_s1, true,
        "effect_specialairlwreflect" => effect_speciallwreflect_s1, false,
        "sound_speciallwreflect" => sound_speciallwreflect_s1, true,
        "sound_specialairlwreflect" => sound_speciallwreflect_s1, true,
        "expression_speciallwreflect" => expression_speciallwreflect_s1, true,
        "expression_specialairlwreflect" => expression_speciallwreflect_s1, true
    );
}
