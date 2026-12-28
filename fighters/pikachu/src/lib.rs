#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod dengeki;
mod dengekidama;
mod kaminari;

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
    Custom { name: "Thunder Wave", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Thunder Shock", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Shocking Skull Bash", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Heavy Skull Bash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Meteor Quick Attack", special: Special::Up, number: 2, statuses: None },
    Custom { name: "High-Capacity Pump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Soaring Elwind", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Quick Feet", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Single-Shot Pump", special: Special::Up, number: 6, statuses: None },
    Custom { name: "Gliding Elwind", special: Special::Up, number: 7, statuses: None },
    Custom { name: "Thunder Burst", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Distant Thunder", special: Special::Down, number: 3, statuses: None },
];

// the lists a custom reads from romfs vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_dengekidama", Special::Neutral),
    ("param_dengeki", Special::Neutral),
    ("param_kaminari", Special::Down),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_PIKACHU, "pikachu", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_PIKACHU, "pikachu", CUSTOM_LISTS, include_str!("../../../romfs/fighter/pikachu/param/vl.prcxml"));
    dengeki::install();
    dengekidama::install();
    kaminari::install();
    let agent = &mut config::agent("pikachu");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}