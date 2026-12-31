#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod gordo;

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

// King Dedede's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Dedede Storm", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Taste Test", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Topspin Gordo", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Bouncing Gordo", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Rising Dedede", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Quick Dedede Jump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Armored Jet Hammer", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Dash Jet Hammer", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_starmissile", Special::Neutral),
    ("param_gordo", Special::Side),
    ("param_star", Special::Up),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_DEDEDE, "dedede", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_DEDEDE, "dedede", CUSTOM_LISTS, include_str!("../../../romfs/fighter/dedede/param/vl.prcxml"));
    let agent = &mut config::agent("dedede");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    gordo::install();
}