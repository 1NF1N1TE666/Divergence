#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod params;

// articles
mod starpiece;
mod tico;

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

const CUSTOMS: &[Custom] = &[
    Custom { name: "Luma Warp", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Power Luma Shot", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Floaty Star Bit", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Shooting Star Bit", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Launch Star Plus", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Launch Star Attack", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Striking Launch Star", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Breezy Launch Star", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Catch & Release", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Guardian Luma", special: Special::Down, number: 3, statuses: None },
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_ROSETTA, "rosetta", CUSTOMS);
    params::install();
    let agent = &mut config::agent("rosetta");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    starpiece::install();
    tico::install();
}
