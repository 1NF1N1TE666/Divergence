// getting hit: hitstun, SDI and DI, bounces, freezes, then knockdowns and holds
use super::*;

// damage statuses: hitstun, launches, floor/wall/ceiling bounces and the DI they allow

// hdr: based on HDR's version (fighters/common/src/general_statuses/damage.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_FighterStatusUniqProcessDamage_leave_stop)]
pub unsafe fn FighterStatusUniqProcessDamage_leave_stop_hook(fighter: &mut L2CFighterCommon, arg2: L2CValue, arg3: L2CValue) -> L2CValue {
    let status_kind = fighter.status();
    if !arg3.get_bool() {
        return 0.into();
    }
    let control_module = *(fighter.module_accessor as *const u64).offset(0x48 / 8) as *const u64;
    let vtable = *control_module;
    let control_module__update: extern "C" fn(*const u64, bool) = std::mem::transmute(*(((vtable as u64) + 0x148) as *const u64));
    control_module__update(control_module, false);
    ShakeModule::stop(fighter.module_accessor);
    let hashmap = fighter.local_func__fighter_status_damage_2();
    // hdr: HDR's ASDI (check_asdi, fighters/common/src/general_statuses/damage.rs): as hitlag ends, the
    // held stick moves the fighter by `hit_stop_delay_auto_mul` times the hit's SDI multiplier, on every hit.
    // none after a throw, as in HDR. bounces get theirs from bounce_release
    if !fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D
    ]) && fighter.global_table[PREV_STATUS_KIND] != FIGHTER_STATUS_KIND_THROWN {
        // claude code: not on electric or paralyze hits
        let attr = damage_attr(fighter);
        if attr != hash40("collision_attr_elec") && attr != hash40("collision_attr_paralyze") {
            asdi(fighter, hashmap["stop_delay_"].get_f32());
        }
    }
    FighterUtil::cheer_damage(fighter.module_accessor);
    fighter.check_ryu_final_damage_03(L2CValue::Bool(true));
    let release_action = fighter.get_int(*FIGHTER_STATUS_DAMAGE_WORK_INT_STOP_RELEASE_ACTION);
    if release_action == *FIGHTER_STATUS_DAMAGE_STOP_RELEASE_ACTION_GROUND_TO_AIR {
        StatusModule::set_situation_kind(fighter.module_accessor, SituationKind(*SITUATION_KIND_AIR), false);
        fighter.global_table[SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_AIR));
        fighter.global_table[PREV_SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
        GroundModule::set_correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_FLY_AIR);
    }
    fighter.set_int(*FIGHTER_STATUS_DAMAGE_STOP_RELEASE_ACTION_NONE, *FIGHTER_STATUS_DAMAGE_WORK_INT_STOP_RELEASE_ACTION);
    let mut damage_motion_kind = fighter.get_int64(*FIGHTER_STATUS_DAMAGE_WORK_INT_MOTION_KIND);
    let mut start_frame = 0.0;
    if damage_motion_kind == hash40("damage_fly_roll") {
        if fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINISH_CAMERA_TARGET) {
            damage_motion_kind = hash40("damage_fly_n");
        }
    }
    let damage_lr = fighter.get_float(*FIGHTER_STATUS_WORK_ID_FLOAT_RESERVE_DAMAGE_LR);
    if damage_lr != 0.0 {
        if damage_lr * fighter.lr() >= 0.0 {
            PostureModule::set_lr(fighter.module_accessor, damage_lr);
            PostureModule::update_rot_y_lr(fighter.module_accessor);
        } else if [*FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR].contains(&status_kind) {
            PostureModule::set_lr(fighter.module_accessor, damage_lr);
            PostureModule::update_rot_y_lr(fighter.module_accessor);   
        } else {
            if !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_KNOCKOUT) {
                let lr = fighter.lr();
                TurnModule::set_turn(fighter.module_accessor, Hash40::new("back_damage"), lr, false, false, true);
                PostureModule::reverse_lr(fighter.module_accessor);
                let back_damage_effective_frame = fighter.get_param_int("common", "back_damage_effective_frame");
                fighter.set_int(back_damage_effective_frame, *FIGHTER_INSTANCE_WORK_ID_INT_BACK_DAMAGE_EFFECTIVE_FRAME);
            }
        }
        fighter.set_float(0.0, *FIGHTER_STATUS_WORK_ID_FLOAT_RESERVE_DAMAGE_LR);
    }
    if damage_motion_kind != hash40("invalid") {
        if damage_motion_kind == hash40("wall_damage") {
            start_frame = fighter.get_param_float("common", "wall_damage_start_frame");
            if MotionModule::is_flag_start_1_frame_from_motion_kind(fighter.module_accessor, Hash40::new("wall_damage")) {
                start_frame -= 1.0;
            }
        }
        if status_kind == *FIGHTER_STATUS_KIND_DAMAGE_FLY {
            if fighter.global_table[DAMAGE_MOTION_KIND_CALLBACK].get_bool() {
                let callable: extern "C" fn(&mut L2CFighterCommon, L2CValue) -> L2CValue = std::mem::transmute(fighter.global_table[DAMAGE_MOTION_KIND_CALLBACK].get_ptr());
                damage_motion_kind = callable(fighter, L2CValue::U64(damage_motion_kind)).get_u64();
            }
        }
        MotionModule::change_motion(fighter.module_accessor, Hash40::new_raw(damage_motion_kind), start_frame, 1.0, false, 0.0, false, false);
        if status_kind != *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL {
            if [*FIGHTER_STATUS_KIND_DAMAGE_AIR, *FIGHTER_STATUS_KIND_DAMAGE_FLY, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR].contains(&status_kind) {
                let is_pierce = fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_TO_PIERCE);
                let rate = fighter.calc_damage_motion_rate(L2CValue::U64(damage_motion_kind), L2CValue::F32(start_frame), L2CValue::Bool(is_pierce)).get_f32();
                fighter.boma().set_rate(rate);
                let damage_fly_angle_compose = fighter.sub_FighterStatusDamage_get_damage_fly_angle_compose().get_i32();
                let damage_fly_angle = FighterUtil::set_damage_fly_angle(fighter.module_accessor, 0.0, 1.0, 360.0, MotionNodeRotateCompose{_address: damage_fly_angle_compose as u8});
                fighter.set_float(damage_fly_angle, *FIGHTER_STATUS_DAMAGE_WORK_FLOAT_ROT_ANGLE);
                fighter.on_flag(*FIGHTER_STATUS_DAMAGE_FLAG_FLY_ROLL_SET_ANGLE);
                WorkModule::set_int64(fighter.module_accessor, hash40("invalid"), *FIGHTER_STATUS_DAMAGE_WORK_INT_MOTION_KIND);
                fighter.on_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_DOWN);
                return 0.into();
            }
        } else {
            if !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINISH_CAMERA_TARGET) {
                let damage_fly_angle_compose = fighter.sub_FighterStatusDamage_get_damage_fly_angle_compose().get_i32();
                let damage_fly_angle = FighterUtil::set_damage_fly_angle(fighter.module_accessor, 0.0, 1.0, 180.0, MotionNodeRotateCompose{_address: damage_fly_angle_compose as u8});
                fighter.set_float(damage_fly_angle, *FIGHTER_STATUS_DAMAGE_WORK_FLOAT_ROT_ANGLE);
                fighter.on_flag(*FIGHTER_STATUS_DAMAGE_FLAG_FLY_ROLL_SET_ANGLE);
            }
            let mut cancel_frame = FighterMotionModuleImpl::get_cancel_frame(fighter.module_accessor, Hash40::new_raw(damage_motion_kind), true);
            if cancel_frame <= 0.0 {
                cancel_frame = MotionModule::end_frame(fighter.module_accessor);
            }
            let reaction_frame_mul_speed_up = fighter.reaction_frame_mul_speed_up().get_f32();
            if 0.0 < reaction_frame_mul_speed_up {
                if !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINISH_CAMERA_TARGET) {
                    let something = WorkModule::get_param_float(fighter.module_accessor, hash40("common"), 0x255c556cd3);
                    let mut frame = reaction_frame_mul_speed_up - something;
                    frame %= cancel_frame;
                    if 0.0 < frame {
                        MotionModule::set_frame(fighter.module_accessor, frame, true);
                    }
                } else {
                    let rate = cancel_frame / reaction_frame_mul_speed_up;
                    fighter.boma().set_rate(rate);
                }
            }
        }
        WorkModule::set_int64(fighter.module_accessor, hash40("invalid"), *FIGHTER_STATUS_DAMAGE_WORK_INT_MOTION_KIND);
    }
    fighter.on_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_DOWN);
    0.into()
}

// claude code: the last hit's collision attribute (damage log)
unsafe fn damage_attr(fighter: &mut L2CFighterCommon) -> u64 {
    fighter.clear_lua_stack();
    lua_args!(fighter, hash40("attr"));
    sv_information::damage_log_value(fighter.lua_state_agent);
    fighter.pop_lua_stack(1).get_u64()
}

// claude code: a nudge can't push a fighter into the floor they're being hit or bounced off: it would
// land them before they ever left it, lying down with hitstun left
unsafe fn off_floor(fighter: &mut L2CFighterCommon, y: f32) -> f32 {
    if fighter.is_status(*FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D) || fighter.is_situation(*SITUATION_KIND_GROUND) {
        y.max(0.0)
    } else {
        y
    }
}

// claude code: the ASDI nudge itself, shared by hits and bounces (bounce_release)
unsafe fn asdi(fighter: &mut L2CFighterCommon, sdi_mul: f32) {
    let stick_x = fighter.left_stick_x();
    let stick_y = fighter.left_stick_y();
    if (stick_x * stick_x + stick_y * stick_y).sqrt() < fighter.get_param_float("common", "hit_stop_delay_stick") {
        return;
    }
    let speed_up_mul = if fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP) {
        fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_SPEED_UP_MAX_MAG)
    } else {
        1.0
    };
    let asdi = sdi_mul * fighter.get_param_float("common", "hit_stop_delay_auto_mul") * speed_up_mul;
    let mut pos = *PostureModule::pos(fighter.module_accessor);
    pos.x += asdi * stick_x;
    pos.y += off_floor(fighter, asdi * stick_y);
    PostureModule::set_pos(fighter.module_accessor, &pos);
}

// claude code: DI, drift DI and SDI/ASDI on knockback collision. a launch that hits a wall, ceiling or
// floor bounces (DAMAGE_FLY_REFLECT_*), and each bounce works like a fresh hit at full strength
// (SDI multiplier 1): held SDI during the bounce's freeze, then DI and ASDI as it lets go
// (bounce_collision). drift DI already covers the bounce statuses (drift_di). the freeze isn't hitlag:
// vanilla's start_damage_reflect_stop (lua2cpp_common) switches the knockback energy off for
// clamp(remaining hitstun x `damage_fly_reflect_stop_frame_rate`, `_min`, `_max`) frames
pub fn is_bounce_status(status_kind: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D
    ].contains(&status_kind)
}

// claude code: in a bounce's freeze: a bounce status whose knockback energy is still switched off
pub unsafe fn is_bounce_freeze(fighter: &mut L2CFighterCommon) -> bool {
    is_bounce_status(fighter.status())
    && !VarModule::is_flag(fighter.battle_object, vars::common::status::BOUNCE_RELEASED)
    && !KineticModule::is_enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE)
}

// claude code: every bounce (floor, wall, ceiling) and every grounded spike rebounds at vanilla's scaled
// speed, but never slower than the bounced fighter's own fall speed (`air_speed_y_stable`) away from the
// surface. only the speed off the surface is floored: floor = up, ceiling = down, wall = sideways,
// keeping the rebound's own side. the other axis carries through untouched. a wall rebound with no
// sideways speed at all has no side to push toward and is left alone
unsafe fn rebound_floor(fighter: &mut L2CFighterCommon) {
    let fall_speed = fighter.get_param_float("air_speed_y_stable", "");
    let speed_x = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
    let speed_y = fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
    let status = fighter.status();
    let speed = if status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D || status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR {
        Vector2f::new(speed_x, speed_y.max(fall_speed))
    } else if status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U {
        Vector2f::new(speed_x, speed_y.min(-fall_speed))
    } else if status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR && speed_x != 0.0 {
        Vector2f::new(speed_x.signum() * speed_x.abs().max(fall_speed), speed_y)
    } else {
        return;
    };
    fighter.set_speed(speed, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
}

// claude code: every launch that lands while still in hitstun floor-bounces, not just spikes. vanilla's
// floor check (sub_AirChkDamageReflectFloor, lua2cpp_common 0x71000fb4d0, decompiled) only
// bounces a fighter on the ground whose knockback energy alone is moving down faster than common
// `damage_fly_reflect_d_speed`, whose last bounce wasn't off the floor, and who has bounced fewer than
// `damage_fly_reflect_max` times. a normal launch falls on gravity, not knockback (its knockback energy
// is still going up or level), so only a spike ever passes. this hands the launch's real fall speed
// (knockback + gravity, from its last airborne frame) to the knockback energy first, so the landing
// looks like a spike to the check and vanilla bounces it the same way. gravity is zeroed with it (its
// share is in the knockback energy now). the "last bounce wasn't off the floor" rule is dropped too, so
// floor bounces can chain; `damage_fly_reflect_max` still caps the total. the rebound scales as vanilla's,
// floored at the fighter's fall speed as the freeze ends (rebound_floor)
unsafe fn launch_statuses() -> [i32; 6] {
    [
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D
    ]
}

// floor bounce check: any launch still in hitstun that lands bounces
#[skyline::hook(replace = L2CFighterCommon_sub_AirChkDamageReflectFloor)]
unsafe fn sub_AirChkDamageReflectFloor_hook(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && fighter.is_status_one_of(&launch_statuses())
    && WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_DAMAGE_FLY_REFLECT_D) {
        let mut fall_speed = VarModule::get_float(fighter.battle_object, vars::common::instance::LAUNCH_SPEED_Y);
        // claude code: DI, drift DI or ASDI can land a launch that is barely falling or still rising, too
        // slow for the check. in hitstun it bounces anyway, keeping whatever vertical speed it had
        if fighter.is_situation(*SITUATION_KIND_GROUND)
        && fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME) > 0.0
        && !FighterStopModuleImpl::is_damage_stop(fighter.module_accessor)
        && (is_bounce_status(fighter.status()) || fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_DOWN)) {
            let bounce_speed = fighter.get_param_float("common", "damage_fly_reflect_d_speed") + 0.1;
            if fall_speed > -bounce_speed {
                fall_speed = -fall_speed.abs().max(bounce_speed);
            }
        }
        let speed_x = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        let speed_y = fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        if fall_speed < speed_y {
            fighter.set_speed(Vector2f::new(speed_x, fall_speed), *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
            // the knockback energy carries the gravity's share of the fall too, so gravity starts
            // over from 0. otherwise it keeps pulling down after the bounce and eats the rebound
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        }
        // the last bounce being off the floor doesn't stop this one. put back if there's no bounce
        let last_dir = fighter.get_int(*FIGHTER_STATUS_WORK_ID_INT_DAMAGE_REFLECT_LAST_DIR);
        if last_dir == *FIGHTER_STATUS_DAMAGE_REFLECT_DIR_DOWN {
            fighter.set_int(*FIGHTER_STATUS_DAMAGE_REFLECT_DIR_NONE, *FIGHTER_STATUS_WORK_ID_INT_DAMAGE_REFLECT_LAST_DIR);
            let ret = call_original!(fighter);
            if !ret.get_bool() {
                fighter.set_int(last_dir, *FIGHTER_STATUS_WORK_ID_INT_DAMAGE_REFLECT_LAST_DIR);
            }
            return ret;
        }
    }
    call_original!(fighter)
}

// claude code: vanilla's floor bounce status (DAMAGE_FLY_REFLECT_D) checks for wall and ceiling bounces
// but never the floor (status_DamageFlyReflectD_Main, lua2cpp_common, decompiled), so a
// fighter still in hitstun after one floor bounce landed and lay down (in game trace: REFLECT_D
// straight to DOWN with 49 frames of hitstun left). once the bounce has left the floor (BOUNCE_AIRBORNE),
// this runs the same floor check DAMAGE_FLY does first, so a launch in hitstun keeps bouncing until
// `damage_fly_reflect_max` (the check's own cap) runs out. one still on the floor (DI or drift DI held it
// there) is pushed off it instead of lying down. only while hitstun is left: out of hitstun the
// bounce lands (in game trace: with no hitstun gate it bounced forever)
#[skyline::hook(replace = L2CFighterCommon_status_DamageFlyReflectD_Main)]
unsafe fn status_DamageFlyReflectD_Main_hook(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.is_situation(*SITUATION_KIND_GROUND)
    && fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME) > 0.0
    && !FighterStopModuleImpl::is_damage_stop(fighter.module_accessor)
    && (is_bounce_status(fighter.status()) || fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_DOWN)) {
        // the bounce status has the floor bounce's own term off
        fighter.enable_transition_term(*FIGHTER_STATUS_TRANSITION_TERM_ID_DAMAGE_FLY_REFLECT_D);
        if VarModule::is_flag(fighter.battle_object, vars::common::status::BOUNCE_AIRBORNE)
        && fighter.sub_AirChkDamageReflectFloor().get_bool() {
            return 0.into();
        }
        // still on the floor: push back off it, with the landing check (sub_AirChkDamageDown) off this frame
        if VarModule::is_flag(fighter.battle_object, vars::common::status::BOUNCE_RELEASED) {
            rebound_floor(fighter);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        }
        WorkModule::unable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_DOWN);
        let ret = call_original!(fighter);
        fighter.enable_transition_term(*FIGHTER_STATUS_TRANSITION_TERM_ID_DOWN);
        return ret;
    }
    call_original!(fighter)
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/damage.rs)
#[skyline::hook(replace = L2CFighterCommon_status_DamageFly_Main)]
unsafe fn status_DamageFly_Main_hook(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINISH_CAMERA_TARGET) {
        if fighter.motion_frame() >= (MotionModule::end_frame(fighter.module_accessor) - 1.0) && MotionModule::rate(fighter.module_accessor) != 0.0 {
            fighter.boma().set_rate(0.0);
        }
        if WorkModule::is_enable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_DAMAGE_FALL) 
        && fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_END_REACTION) {
            fighter.change_status(FIGHTER_STATUS_KIND_DAMAGE_FALL.into(), false.into());
            return 0.into();
        }
        if fighter.sub_DamageFlyCommon().get_bool() {
            return 0.into();
        }
        if !FighterStopModuleImpl::is_damage_stop(fighter.module_accessor) {
            if fighter.sub_AirChkDamageReflectWall().get_bool()
            || fighter.sub_AirChkDamageReflectCeil().get_bool()
            || fighter.sub_AirChkDamageReflectFloor().get_bool() {
                return 0.into();
            }
        }
        fighter.FighterStatusDamage__correctDamageVectorEffect(L2CValue::Bool(false));
    } else {
        if !fighter.status_DamageFinishCamera_exec().get_bool() {
            return 0.into();
        }
        fighter.status_DamageFly_Common();
        fighter.off_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ADJUST_VECTOR);
    }
    0.into()
}

// hdr: based on HDR's version (fighters/common/src/general_statuses/damage.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_exec_damage_elec_hit_stop)]
pub unsafe fn exec_damage_elec_hit_stop_hook(fighter: &mut L2CFighterCommon) {
    let status_kind = fighter.status();
    let hit_stop_frame = fighter.get_int(*FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME);
    if hit_stop_frame > 0 {
        fighter.dec_int(*FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME);
    }
    fighter.sub_FighterStatusDamage_correctDamageVectorExecStop();
    if fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_KOZUKATA_DAMAGE) {
        let clatter_time = ControlModule::get_clatter_time(fighter.module_accessor, 0);
        if clatter_time <= 0.0 {
            fighter.set_int(0, *FIGHTER_STATUS_DAMAGE_WORK_INT_HIT_STOP_FRAME);
            ShakeModule::stop(fighter.module_accessor);
        }
    }
    fighter.clear_lua_stack();
    lua_args!(fighter, hash40("absolute") as u64);
    sv_information::damage_log_value(fighter.lua_state_agent);
    let is_paralyze = fighter.pop_lua_stack(1).get_bool();
    let hashmap = fighter.local_func__fighter_status_damage_2();
    if hit_stop_frame > 0 {
        if is_paralyze
        && fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_PARALYZE_STOP) {
            return;
        }
        // claude code: held SDI (general_statuses/mod.rs) in place of vanilla's flick SDI. a bounce's
        // freeze has its own (bounce_sdi). none on paralyze hits: their long freeze let SDI walk out of it
        if !is_paralyze && !is_bounce_status(fighter.status())
        && damage_attr(fighter) != hash40("collision_attr_paralyze") {
            let sdi_mul = hashmap["stop_delay_"].get_f32();
            if let Some((x, y)) = general_statuses::held_sdi(fighter, sdi_mul) {
                apply_sdi(fighter, x, y);
            }
        }
    } else {
        ShakeModule::stop(fighter.module_accessor);
        fighter.off_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ELEC);
        KineticModule::enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        if fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_KINE_GRAVITY) {
            KineticModule::enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        }
        let release_action = fighter.get_int(*FIGHTER_STATUS_DAMAGE_WORK_INT_STOP_RELEASE_ACTION);
        if release_action == *FIGHTER_STATUS_DAMAGE_STOP_RELEASE_ACTION_GROUND_TO_AIR {
            StatusModule::set_situation_kind(fighter.module_accessor, SituationKind(*SITUATION_KIND_AIR), false);
            fighter.global_table[SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_AIR));
            fighter.global_table[PREV_SITUATION_KIND].assign(&L2CValue::I32(*SITUATION_KIND_GROUND));
            GroundModule::set_correct(fighter.module_accessor, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            fighter.on_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_FLY_AIR);
        }
        fighter.set_int(*FIGHTER_STATUS_DAMAGE_STOP_RELEASE_ACTION_NONE, *FIGHTER_STATUS_DAMAGE_WORK_INT_STOP_RELEASE_ACTION);
        fighter.virtual_ftStatusUniqProcessDamage_init(L2CValue::Bool(true));
        fighter.clear_lua_stack();
        lua_args!(fighter, Hash40::new_raw(0x244371e88f));
        smash::app::sv_battle_object::notify_event_msc_cmd(fighter.lua_state_agent);
        fighter.pop_lua_stack(1);
        let damage_lr = fighter.get_float(*FIGHTER_STATUS_WORK_ID_FLOAT_RESERVE_DAMAGE_LR);
        if damage_lr != 0.0 {
            if damage_lr * fighter.lr() >= 0.0 {
                PostureModule::set_lr(fighter.module_accessor, damage_lr);
                PostureModule::update_rot_y_lr(fighter.module_accessor);
            } else if [*FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR].contains(&status_kind) {
                PostureModule::set_lr(fighter.module_accessor, damage_lr);
                PostureModule::update_rot_y_lr(fighter.module_accessor);   
            } else {
                if !fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_KNOCKOUT) {
                    let lr = fighter.lr();
                    TurnModule::set_turn(fighter.module_accessor, Hash40::new("back_damage"), lr, false, false, true);
                    PostureModule::reverse_lr(fighter.module_accessor);
                    let back_damage_effective_frame = fighter.get_param_int("common", "back_damage_effective_frame");
                    fighter.set_int(back_damage_effective_frame, *FIGHTER_INSTANCE_WORK_ID_INT_BACK_DAMAGE_EFFECTIVE_FRAME);
                }
            }
            fighter.set_float(0.0, *FIGHTER_STATUS_WORK_ID_FLOAT_RESERVE_DAMAGE_LR);
        }
        if fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_PARALYZE_EFFECT) {
            fighter.off_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_PARALYZE_EFFECT);
        }
        fighter.off_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_PARALYZE_STOP);
        fighter.on_flag(*FIGHTER_STATUS_DAMAGE_FLAG_ENABLE_DOWN);
    }
}

// hdr: HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_virtual_ftStatusUniqProcessDamage_exec_common)]
pub unsafe fn virtual_ftStatusUniqProcessDamage_exec_common(fighter: &mut L2CFighterCommon) {
    if [*FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_LUIGI_FINAL_SHOOT,
        ].contains(&fighter.global_table[STATUS_KIND].get_i32()) {
        fighter.ftStatusUniqProcessDamageFly_exec_common();
    }
}

// hdr: HDR's version (fighters/common/src/general_statuses/mod.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_FighterStatusDamage__correctDamageVectorEffect)]
pub unsafe fn FighterStatusDamage__correctDamageVectorEffect(fighter: &mut L2CFighterCommon, param_1: L2CValue) -> L2CValue {
    if fighter.global_table[STATUS_KIND_INTERRUPT] != FIGHTER_STATUS_KIND_DAMAGE_AIR {
        return call_original!(fighter, param_1);
    }
    fighter.global_table[STATUS_KIND_INTERRUPT].assign(&L2CValue::I32(*FIGHTER_STATUS_KIND_DAMAGE_FLY));
    let ret = call_original!(fighter, param_1);
    fighter.global_table[STATUS_KIND_INTERRUPT].assign(&L2CValue::I32(*FIGHTER_STATUS_KIND_DAMAGE_AIR));
    ret
}

// DI on DAMAGE_AIR hits, which don't tumble
pub unsafe extern "C" fn non_tumble_di(fighter: &mut L2CFighterCommon) {
    if fighter.is_status(*FIGHTER_STATUS_KIND_DAMAGE_AIR) {
        fighter.FighterStatusDamage__correctDamageVectorEffect(L2CValue::Bool(false));
    }
}

// claude code: hitstun Z-drop (Ultimate before 1.2.0): the grab button in any hit state drops a held item straight down
pub unsafe extern "C" fn hitstun_z_drop(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if boma.is_button_trigger(Buttons::Catch)
    && fighter.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D
    ])
    && ItemModule::is_have_item(boma, 0) {
        ItemModule::drop_item(boma, 0.0, 0.0, 0);
    }
}

// claude code: inescapable hits. an autolink-angle (362+) or set-knockback (FKB > 0) hitbox locks the foe's
// SDI, ASDI, DI and drift DI until its knockback ends or the foe bounces (a bounce frees them). its knockback doesn't
// stack, and the next hit's doesn't stack on it (stack_knockback, function_hooks/hits.rs). ATTACK marks each hitbox id on
// its attacker (mark_inescapable); the damage event marks the foe per hit (note_inescapable), so every hit
// of a multihit decides for itself and a normal last hit can be DI'd. the lock zeroes common
// hit_stop_delay_flick_mul / hit_stop_delay_auto_mul / damage_fly_correction_max for the foe
// (get_param.rs) and skips drift DI. statuses the lock covers (no bounce statuses):
pub fn hit_statuses() -> [i32; 5] {
    [
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR
    ]
}

// claude code: ATTACK sets or clears hitbox `id`'s inescapable bit on the attacker (fighter or article)
pub unsafe fn mark_inescapable(boma: &mut BattleObjectModuleAccessor, id: i32, on: bool) {
    if !(0..32).contains(&id) || !VarModule::has_var_module(boma.object()) {
        return;
    }
    let ids = VarModule::get_int(boma.object(), vars::common::instance::INESCAPABLE_IDS);
    let ids = if on { ids | (1 << id) } else { ids & !(1 << id) };
    VarModule::set_int(boma.object(), vars::common::instance::INESCAPABLE_IDS, ids);
}

// claude code: a hit landed on `foe` from hitbox `id` of `attacker_id` (DamageModule's damage event,
// modes/on_hit.rs crit_damage_hook). throws (absolute hits) are never inescapable
pub unsafe fn note_inescapable(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) {
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object()) {
        return;
    }
    // this hit's own answer comes after its knockback (is_ice_freeze)
    VarModule::off_flag((*foe).object(), vars::common::instance::FREEZE_PENDING);
    let mut locked = false;
    if !is_abs && (0..32).contains(&id) && sv_battle_object::is_active(attacker_id) {
        let attacker = &mut *sv_battle_object::module_accessor(attacker_id);
        locked = VarModule::has_var_module(attacker.object())
            && VarModule::get_int(attacker.object(), vars::common::instance::INESCAPABLE_IDS) & (1 << id) != 0;
    }
    // still in the last inescapable hit's knockback: this hit replaces it
    let was_locked = is_inescapable(&mut *foe);
    VarModule::set_flag((*foe).object(), vars::common::instance::NO_KNOCKBACK_STACK, locked || was_locked);
    VarModule::set_flag((*foe).object(), vars::common::instance::INESCAPABLE_HIT, locked);
}

// claude code: true while a fighter is in hitstun or knockback from an inescapable hit
pub unsafe fn is_inescapable(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_fighter()
    && VarModule::has_var_module(boma.object())
    && VarModule::is_flag(boma.object(), vars::common::instance::INESCAPABLE_HIT)
    && hit_statuses().contains(&StatusModule::status_kind(boma))
}

// claude code: freezes are ordinary hits. once its knockback is known, the game asks an ice hit whether it freezes. a yes
// is noted and answered no, so the hit gets the normal damage, knockback, hitstun and launch instead of the ICE status, with
// its spin, slow fall, own timer, pop at the end and damage and knockback cuts. freeze (below) does the rest
#[skyline::hook(offset = 0x6c5270)]
unsafe extern "C" fn is_ice_freeze(resolver: u64, boma: *mut BattleObjectModuleAccessor, count: i32) -> bool {
    let ret = original!()(resolver, boma, count);
    if !(*boma).is_fighter() || !VarModule::has_var_module((*boma).object()) {
        return ret;
    }
    if ret {
        VarModule::on_flag((*boma).object(), vars::common::instance::FREEZE_PENDING);
        // the ice built up by weaker hits starts over
        (*boma).set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_ICE_DAMAGE);
        (*boma).set_int(0, *FIGHTER_INSTANCE_WORK_ID_INT_ICE_DAMAGE_COUNT);
    }
    false
}

// claude code: the ice breaks, with the game's own effect and sound (the ICE status' exit)
unsafe fn end_freeze(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let object = fighter.battle_object;
    if !VarModule::is_flag(object, vars::common::instance::FROZEN) {
        return;
    }
    VarModule::off_flag(object, vars::common::instance::FROZEN);
    EffectModule::remove(boma, VarModule::get_int(object, vars::common::instance::FREEZE_EFFECT) as u32, 0);
    FighterUtil::set_ice_exit_effect(boma);
    SoundModule::play_se(boma, Hash40::new_raw(0x11c79826e8), true, false, false, false, enSEType(0));
}

// claude code: no SDI, ASDI, DI or drift DI: an inescapable hit's hitstun, or a freeze, bounces included
pub unsafe fn is_di_locked(boma: &mut BattleObjectModuleAccessor) -> bool {
    is_inescapable(boma)
    || (boma.is_fighter()
        && VarModule::has_var_module(boma.object())
        && VarModule::is_flag(boma.object(), vars::common::instance::FROZEN))
}

// claude code: hitstun gravity: the foe's own, or common `damage_fix_gravity_accel` for everyone out of an inescapable hit
pub unsafe fn hitstun_gravity(boma: *mut BattleObjectModuleAccessor) -> f32 {
    // the last hit was inescapable. asked while the hit's knockback is being set up, before the foe is in a hit status
    if (*boma).is_fighter()
    && VarModule::has_var_module((*boma).object())
    && VarModule::is_flag((*boma).object(), vars::common::instance::INESCAPABLE_HIT) {
        return WorkModule::get_param_float(boma, hash40("common"), hash40("damage_fix_gravity_accel"));
    }
    WorkModule::get_param_float(boma, hash40("air_accel_y"), 0)
}

// claude code: hitstun fall speed, the same way: common `damage_fix_gravity_speed_y_stable`
pub unsafe fn hitstun_fall_speed(boma: *mut BattleObjectModuleAccessor) -> f32 {
    // the last hit was inescapable. asked while the hit's knockback is being set up, before the foe is in a hit status
    if (*boma).is_fighter()
    && VarModule::has_var_module((*boma).object())
    && VarModule::is_flag((*boma).object(), vars::common::instance::INESCAPABLE_HIT) {
        return WorkModule::get_param_float(boma, hash40("common"), hash40("damage_fix_gravity_speed_y_stable"));
    }
    WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0)
}

// claude code: the mark goes once the fighter bounces (DAMAGE_FLY_REFLECT_*, so the bounce and the
// knockback after it get normal DI, SDI, ASDI and drift DI), or is out of hitlag and every hit status
pub unsafe extern "C" fn inescapable_reset(fighter: &mut L2CFighterCommon) {
    if is_bounce_status(fighter.status()) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::INESCAPABLE_HIT);
        return;
    }
    if !StopModule::is_stop(fighter.module_accessor)
    && !StatusModule::is_changing(fighter.module_accessor)
    && !fighter.is_status_one_of(&hit_statuses()) {
        VarModule::off_flag(fighter.battle_object, vars::common::instance::INESCAPABLE_HIT);
    }
}

// drift DI: stick drift during hitstun, bounces and freezes
pub unsafe extern "C" fn drift_di(fighter: &mut L2CFighterCommon) {
    // claude code: none out of an inescapable hit or in a freeze
    if is_di_locked(fighter.boma()) {
        return;
    }
    let damage_statuses = &[
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL,
        *FIGHTER_STATUS_KIND_GUARD_DAMAGE
    ];
    if fighter.is_situation(*SITUATION_KIND_AIR)
    && fighter.is_status_one_of(damage_statuses) 
    && !StopModule::is_stop(fighter.module_accessor) {
        let damage_speed_x = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        let damage_speed_y = fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        let mut initial_speed_x = VarModule::get_float(fighter.battle_object, vars::common::status::INITIAL_KNOCKBACK_VEL_X);
        let mut initial_speed_y = VarModule::get_float(fighter.battle_object, vars::common::status::INITIAL_KNOCKBACK_VEL_Y);
        if initial_speed_x == 0.0 && initial_speed_y == 0.0 {
            VarModule::set_float(fighter.battle_object, vars::common::status::INITIAL_KNOCKBACK_VEL_X, damage_speed_x);
            VarModule::set_float(fighter.battle_object, vars::common::status::INITIAL_KNOCKBACK_VEL_Y, damage_speed_y);
            initial_speed_x = damage_speed_x;
            initial_speed_y = damage_speed_y;
        }
        let drift_value = fighter.left_stick_x() * (0.0075 *  (1.0 - (initial_speed_x.abs() / 3.0).clamp(0.0, 1.0)));
        let drift_value_y = fighter.left_stick_y() * (0.0075 * (1.0 - (initial_speed_y.abs() / 3.0).clamp(0.0, 1.0)));
        fighter.set_speed(Vector2f::new(damage_speed_x + drift_value, damage_speed_y + drift_value_y), *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
    }
}

// claude code: every hit and launch status starts here, with its hitstun set. a throw the fighter guessed, or a combo hit
// after it, starts their grab immunity (grab.rs). a freeze starts here too
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_ftStatusUniqProcessDamage_init_common)]
unsafe fn ftStatusUniqProcessDamage_init_common(fighter: &mut L2CFighterCommon) {
    original!()(fighter);
    let hitstun = fighter.reaction_frame_mul_speed_up().get_f32().ceil() as i32;
    grab::start_grab_immunity(fighter.boma(), hitstun);
    // claude code: a hit status starts (ftStatusUniqProcessDamage_init_common): a freeze puts the ice on, any other hit takes it off
    'start_freeze: {
        let boma = fighter.module_accessor;
        let object = fighter.battle_object;
        if is_bounce_status(fighter.status()) {
            break 'start_freeze;
        }
        end_freeze(fighter);
        if !VarModule::is_flag(object, vars::common::instance::FREEZE_PENDING) {
            break 'start_freeze;
        }
        VarModule::off_flag(object, vars::common::instance::FREEZE_PENDING);
        VarModule::on_flag(object, vars::common::instance::FROZEN);
        // the game's ice writes its handle to an ICE status int, which means something else here, so that's put back
        let kept = fighter.get_int(*FIGHTER_STATUS_ICE_WORK_INT_EFFECT);
        FighterUtil::set_ice_effect(boma, *FIGHTER_STATUS_ICE_WORK_INT_EFFECT);
        VarModule::set_int(object, vars::common::instance::FREEZE_EFFECT, fighter.get_int(*FIGHTER_STATUS_ICE_WORK_INT_EFFECT));
        fighter.set_int(kept, *FIGHTER_STATUS_ICE_WORK_INT_EFFECT);
    }
}

// knockdowns: no getups, a fighter lies for the hitstun they have left and then acts

// claude code: no getup mixups. a fighter knocked down lies there with every getup option (stand,
// roll, getup attack) locked, for as long as the hitstun they still had left when they landed
// (DOWN_FRAME), then can act straight out of lying the way tumble can act out of the air: CancelModule's
// cancel and every ground action, but no getups and no automatic stand. a
// launch in hitstun floor-bounces instead of landing (damage.rs), so a tumble landing (hitstun already
// over) is actionable at once, and only a down that comes while hitstun is still running lies there.
//
// a grab that slams (Ganondorf's Flame Choke) downs them with no hitstun at all: its throw hit's
// knockback never launches them. that down lies for the hitstun the throw would have dealt, worked out
// the way the game does for any hit

// every frame (opff.rs)
pub unsafe fn damage_frame(fighter: &mut L2CFighterCommon) {
    // claude code: held SDI through the freeze, then DI and ASDI once on the first frame out of it. runs
    // every frame from sys_line_system_control_fighter (opff.rs)
    'bounce_collision: {
        // claude code: a floor bounce that has left the floor again can floor-bounce once more (reflect_d_main)
        if fighter.is_status(*FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D)
        && VarModule::is_flag(fighter.battle_object, vars::common::status::BOUNCE_RELEASED)
        && fighter.is_situation(*SITUATION_KIND_AIR) {
            VarModule::on_flag(fighter.battle_object, vars::common::status::BOUNCE_AIRBORNE);
        }
        if !is_bounce_status(fighter.status())
        || VarModule::is_flag(fighter.battle_object, vars::common::status::BOUNCE_RELEASED) {
            break 'bounce_collision;
        }
        if is_bounce_freeze(fighter) {
            if let Some((x, y)) = general_statuses::held_sdi(fighter, 1.0) {
                let y = off_floor(fighter, y);
                apply_sdi(fighter, x, y);
            }
            break 'bounce_collision;
        }
        VarModule::on_flag(fighter.battle_object, vars::common::status::BOUNCE_RELEASED);
        rebound_floor(fighter);
        // DI on a bounce, the same as on a hit: the stick turns the rebound by up to common
        // `damage_fly_correction_max` degrees, toward the stick by how far it's held across the rebound's path
        let speed_x = fighter.get_speed_x(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        let speed_y = fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        let speed = (speed_x * speed_x + speed_y * speed_y).sqrt();
        let mut stick_x = fighter.left_stick_x();
        let mut stick_y = fighter.left_stick_y();
        let stick = (stick_x * stick_x + stick_y * stick_y).sqrt();
        if speed > 0.0 && stick > 0.0 {
            if stick > 1.0 {
                stick_x /= stick;
                stick_y /= stick;
            }
            let across = (speed_x * stick_y - speed_y * stick_x) / speed;
            let angle = (fighter.get_param_float("common", "damage_fly_correction_max") * across).to_radians();
            let (sin, cos) = angle.sin_cos();
            fighter.set_speed(Vector2f::new(speed_x * cos - speed_y * sin, speed_x * sin + speed_y * cos), *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        }
        // DI can turn a floor bounce back down into the floor, so its upward speed is raised again after it
        if fighter.is_status(*FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D) {
            rebound_floor(fighter);
        }
        asdi(fighter, 1.0);
    }
    // claude code: a spike on a grounded fighter never goes through a floor bounce: vanilla turns it into a
    // DAMAGE_FLY_METEOR launch straight up off the ground at its own (killing) speed, with the status's
    // FIGHTER_STATUS_DAMAGE_FLAG_GROUND on (seen in game trace: ground hit, METEOR, speed (0, 5.42)).
    // it gets the same floor as a floor bounce (rebound_floor): on the first airborne frame of the launch,
    // the upward speed is raised to their fall speed if it scaled lower, and the sideways speed is left alone.
    // once per launch (GROUND_METEOR_REBOUND). runs every frame from sys_line_system_control_fighter (opff.rs)
    'ground_meteor_rebound: {
        if !fighter.is_status(*FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR)
        || !fighter.is_situation(*SITUATION_KIND_AIR)
        || StopModule::is_stop(fighter.module_accessor)
        || VarModule::is_flag(fighter.battle_object, vars::common::status::GROUND_METEOR_REBOUND)
        || !fighter.is_flag(*FIGHTER_STATUS_DAMAGE_FLAG_GROUND) {
            break 'ground_meteor_rebound;
        }
        VarModule::on_flag(fighter.battle_object, vars::common::status::GROUND_METEOR_REBOUND);
        if fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE) <= 0.0 {
            // going down off the ground (off a ledge): no rebound to set
            break 'ground_meteor_rebound;
        }
        rebound_floor(fighter);
    }
    // claude code: every frame (sys_line, opff.rs): the launch's vertical speed while it's airborne, 0 outside a launch
    'record_launch_speed: {
        if !fighter.is_status_one_of(&launch_statuses()) {
            // a launch that starts on the ground (a grounded spike) never reads the last launch's speed
            VarModule::set_float(fighter.battle_object, vars::common::instance::LAUNCH_SPEED_Y, 0.0);
            break 'record_launch_speed;
        }
        if !fighter.is_situation(*SITUATION_KIND_AIR) {
            break 'record_launch_speed;
        }
        let speed_y = fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_DAMAGE) + fighter.get_speed_y(*FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        VarModule::set_float(fighter.battle_object, vars::common::instance::LAUNCH_SPEED_Y, speed_y);
    }
    // claude code: every frame (sys_line, opff.rs): a frozen fighter holds still in the ice until the hitstun is over, then can act
    'freeze: {
        let boma = fighter.module_accessor;
        if !VarModule::is_flag(fighter.battle_object, vars::common::instance::FROZEN)
        || StopModule::is_stop(boma)
        || StatusModule::is_changing(boma) {
            break 'freeze;
        }
        let is_hurt = hit_statuses().contains(&fighter.status()) || is_bounce_status(fighter.status());
        if is_hurt && fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME) > 0.0 {
            MotionModule::set_rate(boma, 0.0);
            break 'freeze;
        }
        end_freeze(fighter);
        if is_hurt {
            // the hit's animation was paused, so it can't be what ends the status
            MotionModule::set_rate(boma, 1.0);
            CancelModule::enable_cancel(boma);
        }
    }
    // claude code: every frame (sys_line, opff.rs). on the first lying frame (DOWN_STARTED) DOWN_FRAME is
    // set: the hitstun left (FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME), or with none left and
    // a throw noted, the throw's. a noted throw is dropped on any hit, launch or free
    // status in between (not DAMAGE_FALL: a grab slam ends in it), so it only stands for its own slam.
    // DOWN_FRAME counts down while they lie there; at 0 they act (act_from_lying), here for the lying
    // statuses whose main isn't replaced
    'forced_down: {
        let status = fighter.status();
        let object = fighter.battle_object;
        if [
            *FIGHTER_STATUS_KIND_DAMAGE,
            *FIGHTER_STATUS_KIND_DAMAGE_AIR,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
            *FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY
        ].contains(&status)
        || (status < *FIGHTER_STATUS_KIND_CAPTURE_PULLED || status >= *FIGHTER_STATUS_KIND_SPECIAL_N) {
            VarModule::off_flag(object, vars::common::instance::THROW_PENDING);
            // a guessed throw that never hit (grab.rs)
            VarModule::off_flag(object, vars::common::instance::GRAB_GUESSED);
        }
        if ![
            *FIGHTER_STATUS_KIND_DOWN,
            *FIGHTER_STATUS_KIND_DOWN_WAIT,
            *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE,
            *FIGHTER_STATUS_KIND_DOWN_CONTINUE,
            *FIGHTER_STATUS_KIND_DOWN_SPOT,
            *FIGHTER_STATUS_KIND_DOWN_REFLECT_LR
        ].contains(&status) {
            VarModule::off_flag(object, vars::common::instance::DOWN_STARTED);
            break 'forced_down;
        }
        if !VarModule::is_flag(object, vars::common::instance::DOWN_STARTED) {
            VarModule::on_flag(object, vars::common::instance::DOWN_STARTED);
            let hitstun = fighter.get_float(*FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME).max(0.0).ceil() as i32;
            let lie = if hitstun == 0 && VarModule::is_flag(object, vars::common::instance::THROW_PENDING) {
                // the hitstun the noted throw deals, the game's own way (Rubendal's SSBU calculator,
                // js/formulas.js): knockback ((((p+d)/10 + (p+d)*d/20) * 1.4 * 200/(weight+100)) + 18) * kbg/100 + bkb,
                // or for set knockback (((1 + fkb/2) * 200/(weight+100) * 1.4) + 18) * kbg/100 + bkb, then hitstun
                // floor(max(knockback * damage_frame_mul, 5)) - 1. p+d is their percent now, the throw's damage in.
                // Divergence has no rage, so none is counted
                let damage = VarModule::get_float(object, vars::common::instance::THROW_DAMAGE);
                let kbg = VarModule::get_float(object, vars::common::instance::THROW_KBG);
                let fkb = VarModule::get_float(object, vars::common::instance::THROW_FKB);
                let bkb = VarModule::get_float(object, vars::common::instance::THROW_BKB);
                let percent = DamageModule::damage(fighter.module_accessor, 0);
                let weight_mul = 200.0 / (fighter.get_param_float("weight", "") + 100.0);
                let base = if fkb > 0.0 {
                    (1.0 + fkb / 2.0) * weight_mul * 1.4
                } else {
                    (percent / 10.0 + percent * damage / 20.0) * weight_mul * 1.4
                };
                let knockback = (base + 18.0) * kbg / 100.0 + bkb;
                let mul = fighter.get_param_float("battle_object", "damage_frame_mul");
                ((knockback * mul).max(5.0).floor() - 1.0) as i32
            } else {
                hitstun
            };
            VarModule::off_flag(object, vars::common::instance::THROW_PENDING);
            VarModule::set_int(object, vars::common::instance::DOWN_FRAME, lie);
            // a slam skips the hit statuses that start the grab immunity (damage.rs)
            grab::start_grab_immunity(fighter.boma(), lie);
        }
        if VarModule::get_int(object, vars::common::instance::DOWN_FRAME) > 0 {
            VarModule::dec_int(object, vars::common::instance::DOWN_FRAME);
            break 'forced_down;
        }
        // the two lying loops act from their own main (sub_down_wait_common below)
        if [*FIGHTER_STATUS_KIND_DOWN_WAIT, *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE].contains(&status)
        || StatusModule::is_changing(fighter.module_accessor)
        || StopModule::is_stop(fighter.module_accessor) {
            break 'forced_down;
        }
        act_from_lying(fighter);
    }
    // claude code: every frame (sys_line, opff.rs). a bury, stun or sleep lasts HOLD_FRAMES on the ground, whatever started it, in
    // place of the game's own timer, and has no end in the air. the timer (clatter) is kept at the time left, as their animations
    // and effects read it. at 0 they can act at once, with no pop out of the ground or wake up animation
    'hit_hold: {
        let boma = fighter.module_accessor;
        let object = fighter.battle_object;
        let status = fighter.status();
        let hold = VarModule::get_int(object, vars::common::tuning::HOLD_FRAMES);
        // a stun on a foe in the air: out of the hit's hitlag, they go into the shield break launch (shield.rs)
        if VarModule::is_flag(object, vars::common::instance::AIR_STUN)
        && hit_statuses().contains(&status)
        && !StopModule::is_stop(boma)
        && !StatusModule::is_changing(boma) {
            fighter.set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME);
            StatusModule::change_status_force(boma, *FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY, false);
            break 'hit_hold;
        }
        if ![
            *FIGHTER_STATUS_KIND_BURY,
            *FIGHTER_STATUS_KIND_BURY_WAIT,
            *FIGHTER_STATUS_KIND_BIND,
            *FIGHTER_STATUS_KIND_FURAFURA,
            *FIGHTER_STATUS_KIND_SLEEP_START,
            *FIGHTER_STATUS_KIND_SLEEP,
            *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START,
            *FIGHTER_STATUS_KIND_DAMAGE_SLEEP
        ].contains(&status) {
            VarModule::set_int(object, vars::common::instance::HIT_HOLD_FRAME, 0);
            // asleep in the air: the timer never runs down
            if fighter.is_status_one_of(&[*FIGHTER_STATUS_KIND_SLEEP_FALL, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_FALL])
            && ControlModule::get_clatter_time(boma, 0) > 0.0 {
                ControlModule::set_clatter_time(boma, hold as f32, 0);
            }
            break 'hit_hold;
        }
        let mut left = VarModule::get_int(object, vars::common::instance::HIT_HOLD_FRAME);
        if left == 0 {
            left = hold + 1;
            VarModule::set_int(object, vars::common::instance::HIT_HOLD_FRAME, left);
            grab::start_grab_immunity(fighter.boma(), left);
        }
        // kept up in hitlag too, or the game's own shorter timer could run out first
        if ControlModule::get_clatter_time(boma, 0) > 0.0 {
            ControlModule::set_clatter_time(boma, left as f32, 0);
        }
        if StopModule::is_stop(boma) {
            break 'hit_hold;
        }
        left -= 1;
        VarModule::set_int(object, vars::common::instance::HIT_HOLD_FRAME, left);
        if left > 0 {
            break 'hit_hold;
        }
        fighter.set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_REACTION_FRAME);
        let next = if fighter.is_situation(*SITUATION_KIND_AIR) {
            *FIGHTER_STATUS_KIND_FALL
        } else {
            *FIGHTER_STATUS_KIND_WAIT
        };
        StatusModule::change_status_force(boma, next, false);
    }
}

// claude code: a throw hit (ATTACK_ABS kind THROW, hits.rs) on a held fighter keeps its numbers on
// them, for the down it may put them in. damage is the damage dealt (Aura mode's multiplier in)
pub unsafe fn note_throw(victim: *mut BattleObjectModuleAccessor, damage: f32, kbg: f32, fkb: f32, bkb: f32) {
    let object = (*victim).object();
    VarModule::on_flag(object, vars::common::instance::THROW_PENDING);
    VarModule::set_float(object, vars::common::instance::THROW_DAMAGE, damage);
    VarModule::set_float(object, vars::common::instance::THROW_KBG, kbg);
    VarModule::set_float(object, vars::common::instance::THROW_FKB, fkb);
    VarModule::set_float(object, vars::common::instance::THROW_BKB, bkb);
}

// claude code: a hit landed on `foe` (modes/on_hit.rs crit_damage_hook). a bury or a stun that gets them in the air, where the game
// only launches them, is noted: the launch ends buried (opff.rs), or turns into a stunned fall (hit_hold). every other hit drops the note
pub unsafe fn note_hold(foe: *mut BattleObjectModuleAccessor, attacker_id: u32, id: i32, is_abs: bool) {
    if foe.is_null() || !(*foe).is_fighter() || !VarModule::has_var_module((*foe).object()) {
        return;
    }
    let mut attr = 0;
    if (*foe).is_situation(*SITUATION_KIND_AIR) && sv_battle_object::is_active(attacker_id) {
        let data = AttackModule::attack_data(sv_battle_object::module_accessor(attacker_id), id, is_abs) as *const smash_rs::app::AttackData;
        if !data.is_null() {
            attr = (*data).attr.0;
        }
    }
    VarModule::set_flag((*foe).object(), vars::common::instance::AIR_BURY, attr == hash40("collision_attr_pit_fall"));
    // the game's own break between two stuns counts here too
    VarModule::set_flag((*foe).object(), vars::common::instance::AIR_STUN,
        (attr == hash40("collision_attr_bind") || attr == hash40("collision_attr_bind_extra"))
        && (*foe).get_int(*FIGHTER_INSTANCE_WORK_ID_INT_INVALID_BIND_FRAME) <= 0);
}

// claude code: cancel on, the ground action groups on, and the ground action check WAIT runs. true =
// they acted
unsafe fn act_from_lying(fighter: &mut L2CFighterCommon) -> bool {
    CancelModule::enable_cancel(fighter.module_accessor);
    for group in ([
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_SPECIAL,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ITEM,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_CATCH,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ATTACK,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ESCAPE,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_GUARD,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_JUMP,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND
        ]) {
        WorkModule::enable_transition_term_group(fighter.module_accessor, group);
    }
    fighter.sub_wait_ground_check_common(false.into()).get_bool()
}

// claude code: the body of both lying loops (DOWN_WAIT, DOWN_WAIT_CONTINUE), replaced on the ground.
// vanilla's asks for a getup on any input and after its own timer; with getups sent back to DOWN_WAIT,
// a held input would restart DOWN_WAIT every frame and keep the fighter from acting. this one never
// asks for a getup: it lies until the lying time is up, then acts like WAIT. off the ground vanilla's runs
#[skyline::hook(replace = L2CFighterCommon_sub_down_wait_common)]
unsafe fn sub_down_wait_common(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !fighter.is_situation(*SITUATION_KIND_GROUND) {
        return call_original!(fighter);
    }
    if VarModule::get_int(fighter.battle_object, vars::common::instance::DOWN_FRAME) > 0 {
        return false.into();
    }
    act_from_lying(fighter).into()
}

// claude code: a getup that starts anyway (vanilla's own auto getup, or anything the locked input
// misses) goes back to lying instead. no automatic stand: a downed fighter gets up only by acting
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_DownStand)]
unsafe fn status_pre_DownStand(fighter: &mut L2CFighterCommon) -> L2CValue {
    getup_to_lying(fighter)
}

// getup roll: refused
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_DownStandFb)]
unsafe fn status_pre_DownStandFb(fighter: &mut L2CFighterCommon) -> L2CValue {
    getup_to_lying(fighter)
}

// getup attack: refused
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_DownStandAttack)]
unsafe fn status_pre_DownStandAttack(fighter: &mut L2CFighterCommon) -> L2CValue {
    getup_to_lying(fighter)
}

// sends a getup back to lying
unsafe fn getup_to_lying(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_DOWN_WAIT);
    1.into()
}

// claude code: the pop out of the ground that ends a bury: they stand there, free to act, instead
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_BuryJump)]
unsafe fn status_pre_BuryJump(fighter: &mut L2CFighterCommon) -> L2CValue {
    let next = if fighter.is_situation(*SITUATION_KIND_AIR) { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
    fighter.boma().set_status_kind_interrupt(next);
    1.into()
}

// hdr: this and the hook after it are HDR's (fighters/common/src/general_statuses/down.rs)
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_Down)]
unsafe fn status_pre_Down(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        SituationKind(*SITUATION_KIND_GROUND),
        *FIGHTER_KINETIC_TYPE_GROUND_STOP,
        *GROUND_CORRECT_KIND_GROUND as u32,
        GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        true,
        *FIGHTER_TREADED_KIND_DISABLE,
        false,
        false,
        false,
        0,
        *FIGHTER_STATUS_ATTR_SLOPE_TOP_UNLIMIT as u32,
        0,
        0
    );
    0.into()
}

// launch check: clears the launch speed-up once the launch ends
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_sub_DamageFlyChkUniq)]
unsafe fn sub_DamageFlyChkUniq(fighter: &mut L2CFighterCommon) -> L2CValue {
    let ret = call_original!(fighter);
    if ret.get_bool() {
        if fighter.is_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP) {
            fighter.off_flag(*FIGHTER_INSTANCE_WORK_ID_FLAG_DAMAGE_SPEED_UP);
            fighter.set_float(0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_DAMAGE_SPEED_UP_MAX_MAG);
        }
    }
    ret
}

// claude code: no jab locks. a hit on a fighter lying on the ground never becomes the lying hit
// (DOWN_DAMAGE, which keeps them down for follow-up locks and a forced getup); it becomes a normal
// standing hit reaction instead, so the hit's own knockback decides what happens
#[skyline::hook(replace = smash::lua2cpp::L2CFighterCommon_status_pre_DownDamage)]
unsafe fn status_pre_DownDamage(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.boma().set_status_kind_interrupt(*FIGHTER_STATUS_KIND_DAMAGE);
    1.into()
}

// installs the status hooks once the common nro loads
fn nro_hook(info: &skyline::nro::NroInfo) {
    if info.name == "common" {
        skyline::install_hooks!(
            FighterStatusUniqProcessDamage_leave_stop_hook,
            status_DamageFly_Main_hook,
            status_DamageFlyReflectD_Main_hook,
            sub_AirChkDamageReflectFloor_hook,
            exec_damage_elec_hit_stop_hook,
            ftStatusUniqProcessDamage_init_common,
            virtual_ftStatusUniqProcessDamage_exec_common,
            FighterStatusDamage__correctDamageVectorEffect,
            sub_DamageFlyChkUniq,
            sub_down_wait_common,
            status_pre_Down,
            status_pre_DownStand,
            status_pre_DownStandFb,
            status_pre_DownStandAttack,
            status_pre_BuryJump,
            status_pre_DownDamage
        );
    }
}

// installs this file's hooks
pub fn install() {
    skyline::nro::add_hook(nro_hook);
    skyline::install_hooks!(is_ice_freeze);
    // hdr: HDR's patch (fighters/common/src/general_statuses/damage.rs)
    skyline::patching::Patch::in_text(0x63251c).nop();
}
