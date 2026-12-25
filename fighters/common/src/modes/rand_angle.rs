use super::*;

// the angle a hitbox gets: the same one with the mode off or for 362 and up
pub unsafe fn rand_angle(angle: i32) -> i32 {
    if !config::modes().rand_angle || !(0..=361).contains(&angle) {
        return angle;
    }
    loop {
        let roll = smash::app::sv_math::rand(hash40("fighter"), 363);
        if roll != 360 && roll != angle && !(roll == 0 && angle == 360) {
            return roll;
        }
    }
}
