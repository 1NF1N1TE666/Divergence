#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod shuriken;
mod water;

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
    Custom { name: "Stagnant Shuriken", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Shifting Shuriken", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Shadow Strike", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Shadow Dash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "High-Capacity Pump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Single-Shot Pump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Exploding Attack", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Substitute Ambush", special: Special::Down, number: 3, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_GEKKOUGA, "gekkouga", CUSTOMS);
    let agent = &mut config::agent("gekkouga");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    shuriken::install();
    water::install();
}