// Mega Man's customs that are clones of his jab's buster shot, his simplest projectile with a model: Hyper Bomb and
// Shadow Blade (Metal Blade itself is an item) and Ice Slasher (Crash Bomber sticks to what it hits).
// Articles of their own, flown by the statuses here. The first two are held in his hand until the throw

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// the articles' generate ids, handed out as install() makes them
pub static mut HYPER_BOMB: i32 = -1;
pub static mut SHADOW_BLADE: i32 = -1;
pub static mut ICE_SLASHER: i32 = -1;

// Air Shooter's own hit reaction, which keeps it in play. the buster shot's takes it away on a hit
const AIR_SHOOTER_ON_ATTACK: usize = 0x34d5f80;

// takes the article away
unsafe fn vanish(weapon: &mut L2CWeaponCommon) {
    notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
}

// frames since the throw
unsafe fn flight_frame(boma: *mut BattleObjectModuleAccessor) -> i32 {
    WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE) - WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE)
}

// starts the count of the frames a flight or blast lasts
unsafe fn set_life(boma: *mut BattleObjectModuleAccessor, life: i32) {
    WorkModule::set_int(boma, life, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    WorkModule::set_int(boma, life, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
}

// puts the article in his hand
unsafe fn hold(boma: *mut BattleObjectModuleAccessor, rockman: *mut BattleObjectModuleAccessor) {
    let mut hand = Vector3f::zero();
    ModelModule::joint_global_position(rockman, Hash40::new("havel"), &mut hand, false);
    PostureModule::set_pos(boma, &Vector3f::new(hand.x, hand.y, PostureModule::pos_z(rockman)));
    PostureModule::set_lr(boma, PostureModule::lr(rockman));
}

// pre, for all
unsafe extern "C" fn regular_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NORMAL, *GROUND_CORRECT_KIND_AIR as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

// init, exec and end, for all: nothing of the buster shot's own
unsafe extern "C" fn regular_none(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

// main, for the two he throws: in the hand
unsafe extern "C" fn thrown_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    MotionModule::change_motion(boma, Hash40::new("haved"), 0.0, 1.0, false, 0.0, false, false);
    if let Some(rockman) = config::fighter_of(boma) {
        hold(boma, rockman);
    }
    weapon.fastshift(L2CValue::Ptr(held_loop as *const () as _))
}

// follows the hand until the throw. he was hit out of the special before it: gone
unsafe extern "C" fn held_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let rockman = match config::fighter_of(boma) {
        Some(rockman) if StatusModule::status_kind(rockman) == *FIGHTER_STATUS_KIND_SPECIAL_N => rockman,
        _ => {
            vanish(weapon);
            return 0.into();
        }
    };
    hold(boma, rockman);
    if !VarModule::is_flag((*rockman).object(), vars::rockman::status::BLADE_THROWN) {
        return 0.into();
    }
    // the throw's direction: the stick's, in eighths of a turn as with Metal Blade, or straight ahead
    let (x, y) = 'throw_direction: {
        if !WorkModule::is_flag(rockman, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_STICK_CHECK_ACCEPT) {
            break 'throw_direction (PostureModule::lr(rockman), 0.0);
        }
        let x = WorkModule::get_float(rockman, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLOAT_STICK_X);
        let y = WorkModule::get_float(rockman, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLOAT_STICK_Y);
        let eighth = std::f32::consts::FRAC_PI_4;
        let angle = (y.atan2(x) / eighth).round() * eighth;
        (angle.cos(), angle.sin())
    };
    sv_kinetic_energy!(set_stable_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
    sv_kinetic_energy!(set_limit_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
    MotionModule::change_motion(boma, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    if config::custom_number(boma, Special::Neutral) == 2 {
        set_life(boma, VarModule::get_int(weapon.battle_object, vars::rockman::tuning::BOMB_LIFE));
        let bomb_speed = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_SPEED);
        let bomb_toss = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_TOSS);
        let bomb_speed_y_max = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_SPEED_Y_MAX);
        sv_kinetic_energy!(set_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, x * bomb_speed, (y * bomb_speed + bomb_toss).min(bomb_speed_y_max));
        let bomb_gravity = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_GRAVITY);
        sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, -bomb_gravity);
        weapon.fastshift(L2CValue::Ptr(bomb_loop as *const () as _))
    } else {
        set_life(boma, VarModule::get_int(weapon.battle_object, vars::rockman::tuning::BLADE_LIFE));
        let blade_speed = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BLADE_SPEED);
        sv_kinetic_energy!(set_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, x * blade_speed, y * blade_speed);
        weapon.fastshift(L2CValue::Ptr(blade_loop as *const () as _))
    }
}

// stops it and plays its "explode" motion: Hyper Bomb's blast, Ice Slasher's break
unsafe fn burst(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    set_life(boma, VarModule::get_int(weapon.battle_object, vars::rockman::tuning::BURST_FRAMES));
    sv_kinetic_energy!(set_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    PostureModule::set_rot(boma, &Vector3f::zero(), 0);
    MotionModule::change_motion(boma, Hash40::new("explode"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(burst_loop as *const () as _))
}

// Hyper Bomb: an arc, blown up by a hit, the ground or its fuse. the blast keeps the contact's hit list, so the foe it
// landed on isn't hit twice
unsafe extern "C" fn bomb_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    PostureModule::set_rot(boma, &Vector3f::new(flight_frame(boma) as f32 * VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_SPIN), 0.0, 0.0), 0);
    if KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) <= -VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BOMB_SPEED_Y_MAX) {
        sv_kinetic_energy!(set_accel, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    }
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) > 0
    && !AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_ALL)
    && !GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        return 0.into();
    }
    burst(weapon)
}

// the burst, then gone
unsafe extern "C" fn burst_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 {
        vanish(weapon);
    }
    0.into()
}

// Shadow Blade: straight through foes, and back the way it came halfway
unsafe extern "C" fn blade_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    PostureModule::set_rot(boma, &Vector3f::new(flight_frame(boma) as f32 * VarModule::get_float(weapon.battle_object, vars::rockman::tuning::BLADE_SPIN), 0.0, 0.0), 0);
    if flight_frame(boma) == VarModule::get_int(weapon.battle_object, vars::rockman::tuning::BLADE_TURN_BACK) {
        let x = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        let y = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        sv_kinetic_energy!(set_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -x, -y);
    }
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 || GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        vanish(weapon);
    }
    0.into()
}

// Ice Slasher: from the buster, straight ahead
unsafe extern "C" fn ice_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if let Some(rockman) = config::fighter_of(boma) {
        let lr = PostureModule::lr(rockman);
        PostureModule::set_lr(boma, lr);
        PostureModule::set_pos(boma, &Vector3f::new(PostureModule::pos_x(rockman) + VarModule::get_float(weapon.battle_object, vars::rockman::tuning::ICE_OFFSET_X) * lr, PostureModule::pos_y(rockman) + VarModule::get_float(weapon.battle_object, vars::rockman::tuning::ICE_OFFSET_Y), PostureModule::pos_z(rockman)));
    }
    set_life(boma, VarModule::get_int(weapon.battle_object, vars::rockman::tuning::ICE_LIFE));
    sv_kinetic_energy!(set_stable_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
    sv_kinetic_energy!(set_limit_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -1.0, -1.0);
    let ice_speed = VarModule::get_float(weapon.battle_object, vars::rockman::tuning::ICE_SPEED);
    sv_kinetic_energy!(set_speed, weapon, WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, ice_speed * PostureModule::lr(boma), 0.0);
    MotionModule::change_motion(boma, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(ice_loop as *const () as _))
}

// Ice Slasher: through foes, broken by the ground or its reach
unsafe extern "C" fn ice_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 || GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32) {
        return burst(weapon);
    }
    0.into()
}

// Mega Man's side special: a second shot while the ice is still out is a misfire, as with Crash Bomber
pub unsafe extern "C" fn special_s_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if ArticleModule::is_exist(fighter.module_accessor, ICE_SLASHER) {
        WorkModule::on_flag(fighter.module_accessor, *FIGHTER_ROCKMAN_STATUS_SPECIAL_S_WORK_ID_FLAG_ALREADY_EXIST_CRASHBOMB);
    }
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_S)(fighter)
}

// Mega Man's neutral special: a second throw while the first is still out is the empty one, as with Metal Blade
pub unsafe extern "C" fn special_n_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if ArticleModule::is_exist(boma, HYPER_BOMB) || ArticleModule::is_exist(boma, SHADOW_BLADE) {
        WorkModule::on_flag(boma, *FIGHTER_ROCKMAN_STATUS_SPECIAL_N_WORK_ID_FLAG_ALREADY_EXIST_METALBLADE);
    }
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_N)(fighter)
}

// installs the articles with their scripts and statuses
pub fn install() {
    unsafe {
        let on_attack = skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize + AIR_SHOOTER_ON_ATTACK;
        let make = |special, number, name| {
            let (kind, id) = clones::register_own(*FIGHTER_KIND_ROCKMAN, "rockman", *WEAPON_KIND_ROCKMAN_ROCKBUSTER, special, number, name);
            if kind >= 0 {
                smashline::replace_weapon_vtable(kind, smashline::WeaponVtableSlot::WeaponOnAttackMask, on_attack);
            }
            id
        };
        HYPER_BOMB = make(Special::Neutral, 2, "hyperbomb");
        SHADOW_BLADE = make(Special::Neutral, 3, "shadowblade");
        ICE_SLASHER = make(Special::Side, 2, "iceslasher");
    }
    let agents: [(&str, fn(&mut Agent), unsafe extern "C" fn(&mut L2CWeaponCommon) -> L2CValue); 3] = [
        ("rockman_hyperbomb", acmd::install_bomb, thrown_main),
        ("rockman_shadowblade", acmd::install_blade, thrown_main),
        ("rockman_iceslasher", acmd::install_ice, ice_main)
    ];
    for (name, scripts, main) in agents {
        let agent = &mut config::agent(name);
        scripts(agent);
        agent.status(Pre, *WEAPON_ROCKMAN_ROCKBUSTER_STATUS_KIND_REGULAR, regular_pre);
        agent.status(Init, *WEAPON_ROCKMAN_ROCKBUSTER_STATUS_KIND_REGULAR, regular_none);
        agent.status(Main, *WEAPON_ROCKMAN_ROCKBUSTER_STATUS_KIND_REGULAR, main);
        agent.status(Exec, *WEAPON_ROCKMAN_ROCKBUSTER_STATUS_KIND_REGULAR, regular_none);
        agent.status(End, *WEAPON_ROCKMAN_ROCKBUSTER_STATUS_KIND_REGULAR, regular_none);
        agent.install();
    }
}
