#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Luigi's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod fireball;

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
    Custom { name: "Bouncing Fireball", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Iceball", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Floating Missile", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Quick Missile", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Shadow Strike", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Shadow Dash", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Close Combat", special: Special::Side, number: 6, statuses: None },
    Custom { name: "Unyielding Blade", special: Special::Side, number: 7, statuses: None },
    Custom { name: "Relentless Missile", special: Special::Side, number: 8, statuses: None },
    Custom { name: "Raging Missile", special: Special::Side, number: 9, statuses: None },
    Custom { name: "Flaming Missile", special: Special::Side, number: 10, statuses: None },
    Custom { name: "Stunning Missile", special: Special::Side, number: 11, statuses: None },
    Custom { name: "Shocking Missile", special: Special::Side, number: 12, statuses: None },
    Custom { name: "Heavy Missile", special: Special::Side, number: 13, statuses: None },
    Custom { name: "Fiery Jump Punch", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Burial Header", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Mach Cyclone", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Clothesline Cyclone", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_fireball", Special::Neutral),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_LUIGI, "luigi", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_LUIGI, "luigi", CUSTOM_LISTS, include_str!("../../../romfs/fighter/luigi/param/vl.prcxml"));
    let agent = &mut config::agent("luigi");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    fireball::install();
}
