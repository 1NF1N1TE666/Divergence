#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod hooks;
mod cannonball;
mod kart;
mod remainclown;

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

// Bowser Jr.'s Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Piercing Cannon", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Air Cannon", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Koopa Drift", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Grounding Dash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Meteor Ejection", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Koopa Meteor", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Impatient Mechakoopa", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Big Mechakoopa", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_cannonball", Special::Neutral),
    ("param_remainclown", Special::Up),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_KOOPAJR, "koopajr", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_KOOPAJR, "koopajr", CUSTOM_LISTS, include_str!("../../../romfs/fighter/koopajr/param/vl.prcxml"));
    let agent = &mut config::agent("koopajr");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    cannonball::install();
    kart::install();
    remainclown::install();
    hooks::install();
}