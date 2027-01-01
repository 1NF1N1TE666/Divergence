use super::*;
use globals::*;

pub fn install(agent: &mut Agent) {
    agent.status(End, *FIGHTER_STATUS_KIND_SPECIAL_LW, fighters::common::general_statuses::exploding_end);
    agent.status(End, *FIGHTER_JACK_STATUS_KIND_SPECIAL_LW_END, fighters::common::general_statuses::exploding_end);
}
