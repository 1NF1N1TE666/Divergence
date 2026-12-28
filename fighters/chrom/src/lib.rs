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
    Custom { name: "Furious Eruption", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Effortless Blade", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Heavy Blade", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Aether Drive", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Aether Wave", special: Special::Up, number: 3, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_CHROM, "chrom", CUSTOMS);
    let agent = &mut config::agent("chrom");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}