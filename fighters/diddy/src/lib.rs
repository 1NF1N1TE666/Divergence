#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Diddy Kong's entry point: installs his scripts, his customs, his barrels and his items' hooks.

pub mod acmd;
pub mod opff;
pub mod status;

mod barreljet;
mod hooks;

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

// Diddy's Sm4sh customs. his peanuts' and bananas' part is in hooks.rs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Popgun", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Jumbo Peanuts", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Back Flip", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Flying Monkey Flip", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Rocketbarrel Attack", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Rocketbarrel Kaboom", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Shocking Banana Peel", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Battering Banana Peel", special: Special::Down, number: 3, statuses: None },
];

// the lists the game doesn't read by the custom's number itself
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_barreljet", Special::Up),
];

// installs this fighter's scripts, customs, article and hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_DIDDY, "diddy", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_DIDDY, "diddy", CUSTOM_LISTS, include_str!("../../../romfs/fighter/diddy/param/vl.prcxml"));
    let agent = &mut config::agent("diddy");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    barreljet::install();
    hooks::install();
}
