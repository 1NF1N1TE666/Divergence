use super::*;

mod acmd;

pub fn install() {
    let agent = &mut config::agent("palutena_reflectionboard");
    acmd::install(agent);
    agent.install();
}
