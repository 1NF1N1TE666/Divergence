use super::*;

// claude code: rand_angle mode. every knockback angle that isn't 362 or an autolink (363-368) is rolled again, evenly, to any
// other angle a hitbox can have: 0-359, 361 or 362. 360 counts as 0. hitboxes as they're set (function_hooks/attack.rs, on
// AttackModule's set_attack, where HDR rolls its random angle mode) and throws (ATTACK_ABS), everyone's, hazards too
unsafe fn is_rand_angle_on() -> bool {
    config::modes().rand_angle
}

// the angle a hitbox gets: the same one with the mode off or for 362 and up
pub unsafe fn rand_angle(angle: i32) -> i32 {
    if !is_rand_angle_on() || !(0..=361).contains(&angle) {
        return angle;
    }
    loop {
        let roll = smash::app::sv_math::rand(hash40("fighter"), 363);
        if roll != 360 && roll != angle && !(roll == 0 && angle == 360) {
            return roll;
        }
    }
}
