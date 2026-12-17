use super::*;

mod ground;
mod tilts;
mod smashes;
mod aerials;
pub mod specials;
mod throws;
mod other;

pub fn install(agent: &mut Agent) {
    ground::install(agent);
    tilts::install(agent);
    smashes::install(agent);
    aerials::install(agent);
    specials::install(agent);
    throws::install(agent);
    other::install(agent);
}

pub fn install_gimmickjump(agent: &mut Agent) {
    specials::install_gimmickjump(agent);
}
