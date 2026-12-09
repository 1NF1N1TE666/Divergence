use super::*;

mod ground;
mod tilts;
mod smashes;
mod aerials;
mod specials;
mod specials_s;
mod specials_hi;
mod specials_lw;
mod throws;
mod other;

pub fn install(agent: &mut Agent) {
    ground::install(agent);
    tilts::install(agent);
    smashes::install(agent);
    aerials::install(agent);
    specials::install(agent);
    specials_s::install(agent);
    specials_hi::install(agent);
    specials_lw::install(agent);
    throws::install(agent);
    other::install(agent);
}