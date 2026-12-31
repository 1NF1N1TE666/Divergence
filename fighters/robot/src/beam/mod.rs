// R.O.B.'s laser. Wide-Angle Beam's and Infinite Robo Beam's are Dionysus clones of it (article_clones.rs)

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// makes the clones and installs their scripts
pub fn install() {
    article_clones::register(*FIGHTER_KIND_ROBOT, "robot", *WEAPON_KIND_ROBOT_BEAM, Special::Neutral, &[(2, "beam_wide"), (3, "beam_infinite")]);

    let agent = &mut config::agent("robot_beam_wide");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("robot_beam_infinite");
    acmd::install_c3(agent);
    agent.install();
}
