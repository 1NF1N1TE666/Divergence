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

// the counters of Greninja, Ike, Little Mac and Marth
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Revenge", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Revenge", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Revenge", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Revenge", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Revenge", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Revenge", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Revenge", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Revenge", special: Special::Down, number: 9, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_GAOGAEN, "gaogaen", CUSTOMS);
    let agent = &mut config::agent("gaogaen");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}