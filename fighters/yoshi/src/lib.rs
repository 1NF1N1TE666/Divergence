#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Yoshi's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod tamago;
mod star;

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
    Custom { name: "Lick", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Egg Launch", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Heavy Egg Roll", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Light Egg Roll", special: Special::Side, number: 3, statuses: None },
    Custom { name: "High Jump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Timed Egg Throw", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Star Bomb", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Crushing Bomb", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Turbulent Bomb", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Slip Bomb", special: Special::Down, number: 5, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_tamago", Special::Up),
    ("param_star", Special::Down),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_YOSHI, "yoshi", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_YOSHI, "yoshi", CUSTOM_LISTS, include_str!("../../../romfs/fighter/yoshi/param/vl.prcxml"));
    let agent = &mut config::agent("yoshi");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    tamago::install();
    star::install();
}