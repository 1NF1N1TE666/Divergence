#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Mr. Game & Watch's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod food;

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
    Custom { name: "XXL Chef", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Short-Order Chef", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Extreme Judge", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Chain Judge", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Heavy Trampoline", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Trampoline Launch", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Efficient Panic", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Panic Overload", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_food", Special::Neutral),
    ("param_absorber", Special::Down),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_GAMEWATCH, "gamewatch", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_GAMEWATCH, "gamewatch", CUSTOM_LISTS, include_str!("../../../romfs/fighter/gamewatch/param/vl.prcxml"));
    let agent = &mut config::agent("gamewatch");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    food::install();
}