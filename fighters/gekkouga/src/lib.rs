#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod shuriken;
mod water;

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
    Custom { name: "Stagnant Shuriken", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Shifting Shuriken", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Blast Shot", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Electromagnetic Net", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Shadow Strike", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Shadow Dash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Unyielding Blade", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Raging Shadow Sneak", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Stunning Shadow Sneak", special: Special::Side, number: 6, statuses: None },
    Custom { name: "Floating Shadow Sneak", special: Special::Side, number: 7, statuses: None },
    Custom { name: "Quick Shadow Sneak", special: Special::Side, number: 8, statuses: None },
    Custom { name: "Shocking Shadow Sneak", special: Special::Side, number: 9, statuses: None },
    Custom { name: "Heavy Shadow Sneak", special: Special::Side, number: 10, statuses: None },
    Custom { name: "High-Capacity Pump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Single-Shot Pump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Meteor Hydro Pump", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Hydro Feet", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Exploding Attack", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Substitute Ambush", special: Special::Down, number: 3, statuses: None },
];

// the lists a custom reads from romfs vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_shuriken", Special::Neutral),
    ("param_water", Special::Up),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_GEKKOUGA, "gekkouga", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_GEKKOUGA, "gekkouga", CUSTOM_LISTS, include_str!("../../../romfs/fighter/gekkouga/param/vl.prcxml"));
    let agent = &mut config::agent("gekkouga");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    shuriken::install();
    water::install();
}