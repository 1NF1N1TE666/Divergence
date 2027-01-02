// the Pikmin article: its custom scripts
use super::*;
mod acmd;

// adds them to the Pikmin's agent
pub fn install() {
    acmd::install();
}
