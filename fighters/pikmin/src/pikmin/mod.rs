// the Pikmin article: its custom scripts
use super::*;
mod acmd;

// adds them to the Pikmin's agent
pub fn install() {
    let agent = &mut config::agent("pikmin_pikmin");
    acmd::install(agent);
    agent.install();
}
