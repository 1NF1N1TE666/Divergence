// R.O.B.'s laser. Wide-Angle Beam's and Infinite Robo Beam's are Dionysus clones of it (clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    clones::register(*FIGHTER_KIND_ROBOT, "robot", *WEAPON_KIND_ROBOT_BEAM, Special::Neutral, &[(2, "beam_wide"), (3, "beam_infinite")]);

    acmd::install();
}
