#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod wariobike;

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

// Wario's Sm4sh customs. the bike's own part is in wariobike/
const CUSTOMS: &[Custom] = &[
    Custom { name: "Inhaling Chomp", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Garlic Breath", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Speeding Bike", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Burying Bike", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Widescrew", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Corkscrew Leap", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Rose-Scented Waft", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Quick Waft", special: Special::Down, number: 3, statuses: None },
];

// the lists the game doesn't read by the custom's number itself
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_wariobike", Special::Side),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_WARIO, "wario", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_WARIO, "wario", CUSTOM_LISTS, include_str!("../../../romfs/fighter/wario/param/vl.prcxml"));

    let agent = &mut config::agent("wario");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    wariobike::install();
}
