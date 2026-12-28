#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod decisive;
pub mod status;

use smash::{
    lib::{
        L2CValue,
        LuaConst,
    },
    app::{
        *,
        self,
        sv_animcmd::{
            frame,
            wait
        },
        lua_bind::*
    },
    hash40,
    lib::lua_const::*,
    lua2cpp::*,
    phx::*
};
use smash_script::{
    *,
    macros::*
};
use crate::{
    *,
    ext::*,
    consts::*,
};
use smashline::*;
use config::{Custom, Special};

// claude code: Sm4sh's custom specials. Monado Arts itself stays Ultimate's; Decisive (longer, stronger arts that can't be
// switched or cancelled) and Hyper (short, extreme arts) are Ultimate's arts scaled by what each changed on Sm4sh's (vl.prcxml)
const CUSTOMS: &[Custom] = &[
    Custom { name: "Decisive Monado Arts", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Hyper Monado Arts", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Back Slash Leap", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Back Slash Charge", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Advancing Air Slash", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Mighty Air Slash", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Dash Vision", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Power Vision", special: Special::Down, number: 3, statuses: None },
];

// installs this fighter's customs and scripts
pub fn install() {
    config::register_customs(*FIGHTER_KIND_SHULK, "shulk", CUSTOMS);
    decisive::install();
    let agent = &mut config::agent("shulk");
    acmd::install(agent);
    status::install(agent);
    agent.install();
}