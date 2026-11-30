use super::*;

mod acmd;

pub fn install() {
    let agent = &mut config::agent("gamewatch_food");
    acmd::install(agent);
    agent.install();
}
