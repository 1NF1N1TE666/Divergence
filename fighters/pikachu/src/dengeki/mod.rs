// Pikachu's ground Thunder Jolt article: its custom clones (article_clones.rs), Thunder Shock's end and Thunder Wave's bounce

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

unsafe extern "C" fn thunder_shock_end(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let life_out = (*boma).status_frame() > 0 && WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 1;
    if !life_out {
        return;
    }
    AttackModule::clear_all(boma);
    EFFECT_OFF_KIND(weapon, Hash40::new("pikachu_dengeki"), false, true);
    notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
}

// claude code: Thunder Wave's missed bounces. the jolt's ball swings through the floor and back on every hop, and
// only a floor touch during the swing starts the next hop. a ball that crossed a surface since last frame without
// the game seeing the touch gets the same bounce here
unsafe extern "C" fn thunder_wave_bounce(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let object = (*boma).object();
    let ball = joint_pos(boma, Hash40::new("sphere"), true);
    let last_x = VarModule::get_float(object, vars::pikachu::instance::JOLT_X);
    let last_y = VarModule::get_float(object, vars::pikachu::instance::JOLT_Y);
    VarModule::set_float(object, vars::pikachu::instance::JOLT_X, ball.x);
    VarModule::set_float(object, vars::pikachu::instance::JOLT_Y, ball.y);
    let frame = MotionModule::frame(boma);
    let (move_x, move_y) = (ball.x - last_x, ball.y - last_y);
    let length = (move_x * move_x + move_y * move_y).sqrt();
    // frame 2 on: frame 1 has no spot from this hop to start from. the swing ends at 24
    if frame < 1.5 || frame >= 24.0 || length < 0.01 {
        return;
    }
    // starts 1 unit back, so a ball that stopped right on the surface counts
    let back = 1.0 / length;
    let start = Vector2f::new(last_x - move_x * back, last_y - move_y * back);
    let ray = Vector2f::new(move_x * (1.0 + back), move_y * (1.0 + back));
    let Some((pos, normal)) = ray_hit(boma, &start, &ray) else { return };
    if normal.x * move_x + normal.y * move_y >= 0.0 {
        return;
    }
    EffectModule::remove_all(boma, 0, 0);
    if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE) <= 0 {
        AttackModule::clear_all(boma);
        notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
        return;
    }
    PostureModule::set_pos(boma, &Vector3f::new(pos.x + normal.x * 0.1, pos.y + normal.y * 0.1, GroundModule::get_z(boma)));
    PostureModule::set_rot(boma, &Vector3f::new(normal.x.atan2(normal.y).to_degrees() * PostureModule::lr(boma), 0.0, 0.0), 0);
    MotionModule::set_frame(boma, 0.0, true);
    MotionAnimcmdModule::call_script_single(boma, *WEAPON_ANIMCMD_EFFECT, Hash40::new("effect_regular"), -1);
}

pub fn install() {
    article_clones::register(*FIGHTER_KIND_PIKACHU, "pikachu", *WEAPON_KIND_PIKACHU_DENGEKI, Special::Neutral, &[(2, "dengeki_c2"), (3, "dengeki_c3")]);

    let agent = &mut config::agent("pikachu_dengeki_c2");
    acmd::install_c2(agent);
    agent.on_line(Main, thunder_wave_bounce);
    agent.install();

    let agent = &mut config::agent("pikachu_dengeki_c3");
    acmd::install_c3(agent);
    agent.on_line(Main, thunder_shock_end);
    agent.install();
}
