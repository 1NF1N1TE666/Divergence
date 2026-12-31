#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod sword;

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
    Custom { name: "Tempest", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Furious Eruption", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Close Combat", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Unyielding Blade", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Shadow Strike", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Shadow Dash", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Relentless Quick Draw", special: Special::Side, number: 6, statuses: None },
    Custom { name: "Raging Quick Draw", special: Special::Side, number: 7, statuses: None },
    Custom { name: "Flaming Quick Draw", special: Special::Side, number: 8, statuses: None },
    Custom { name: "Stunning Quick Draw", special: Special::Side, number: 9, statuses: None },
    Custom { name: "Floating Quick Draw", special: Special::Side, number: 10, statuses: None },
    Custom { name: "Quicker Draw", special: Special::Side, number: 11, statuses: None },
    Custom { name: "Shocking Quick Draw", special: Special::Side, number: 12, statuses: None },
    Custom { name: "Heavy Quick Draw", special: Special::Side, number: 13, statuses: None },
    Custom { name: "Aether Drive", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Aether Wave", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Paralyzing Counter", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Smash Counter", special: Special::Down, number: 3, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_IKE, "ike", CUSTOMS);
    let agent = &mut config::agent("ike");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    sword::install();
}