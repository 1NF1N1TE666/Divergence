#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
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

const CUSTOMS: &[Custom] = &[
    Custom { name: "Tempest", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Furious Flare Blade", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Effortless Double-Edge Dance", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Heavy Double-Edge Dance", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Soaring Slash Drive", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Soaring Slash Wave", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Exploding Counter", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Counter", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Counter", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Counter", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Counter", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Counter", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Counter", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Counter", special: Special::Down, number: 9, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_CHROM, "chrom", CUSTOMS);
    let agent = &mut config::agent("chrom");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}