#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod bowarrow;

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
    Custom { name: "Piercing Bow", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Guiding Bow", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Electrocut Arm", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Quickshock Arm", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Striking Flight", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Breezy Flight", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Power of Flight Plus", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Power of Flight Attack", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Impact Orbitars", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Amplifying Orbitars", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_bowarrow", Special::Neutral),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_PITB, "pitb", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_PITB, "pitb", CUSTOM_LISTS, include_str!("../../../romfs/fighter/pitb/param/vl.prcxml"));
    let agent = &mut config::agent("pitb");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    bowarrow::install();
}