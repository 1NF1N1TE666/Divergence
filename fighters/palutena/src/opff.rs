use super::*;
use globals::*;

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, status::super_speed::cooldown);
    agent.on_line(Main, status::jump_glide::helpless_aerial);
    agent.on_line(Main, status::lightweight::timers);
    agent.on_line(Main, status::special_n::column_off);
    agent.on_line(Main, status::special_n::flame_flick);
    agent.on_start(status::reset);
}