use super::*;
use globals::*;

pub fn install(agent: &mut Agent) {
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, rockbuster::special_n_main);
    agent.status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, rockbuster::special_s_main);
}
