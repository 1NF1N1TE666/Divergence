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
    Custom { name: "Shadow Strike", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Shadow Dash", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Close Combat", special: Special::Side, number: 6, statuses: Some(status::close_combat) },
    Custom { name: "Unyielding Blade", special: Special::Side, number: 7, statuses: None },
    Custom { name: "Relentless Skull Bash", special: Special::Side, number: 8, statuses: Some(status::relentless) },
    Custom { name: "Raging Skull Bash", special: Special::Side, number: 9, statuses: None },
    Custom { name: "Flaming Skull Bash", special: Special::Side, number: 10, statuses: Some(status::flaming) },
    Custom { name: "Stunning Skull Bash", special: Special::Side, number: 11, statuses: None },
    Custom { name: "Floating Skull Bash", special: Special::Side, number: 12, statuses: None },
    Custom { name: "Quick Skull Bash", special: Special::Side, number: 13, statuses: None },
    Custom { name: "Meteor Quick Attack", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Quick Feet", special: Special::Up, number: 3, statuses: None },
    Custom { name: "High-Capacity Quick Attack", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Single-Shot Quick Attack", special: Special::Up, number: 5, statuses: None },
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