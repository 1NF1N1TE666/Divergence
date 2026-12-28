#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod hooks;
pub mod opff;
pub mod status;

// articles
pub mod elwind;
pub mod gigafire;
pub mod thunder;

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
use config::{Custom, Edit, Special};

const CUSTOMS: &[Custom] = &[
    Custom { name: "Thunder+", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Speed Thunder", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Arcfire+", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Fire Wall", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Soaring Elwind", special: Special::Up, number: 2, statuses: None },
    Custom { name: "High-Capacity Pump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Meteor Quick Attack", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Gliding Elwind", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Single-Shot Pump", special: Special::Up, number: 6, statuses: None },
    Custom { name: "Quick Feet", special: Special::Up, number: 7, statuses: None },
    Custom { name: "Distant Nosferatu", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Goetia", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_thunder", Special::Neutral),
    ("param_gigafire", Special::Side),
    ("param_elwind", Special::Up),
];

const EDITS: &[Edit] = &[
    Edit { name: "perma_levin", params: &[] },
    Edit { name: "perma_thunder", params: &[] },
    Edit { name: "perma_arcfire", params: &[] },
    Edit { name: "perma_elwind", params: &[] },
    Edit { name: "perma_nosferatu", params: &[] },
    Edit { name: "perma_tomes", params: &[] },
    Edit { name: "perma_all", params: &[] },
    Edit { name: "no_levin", params: &[] },
    Edit { name: "no_thunder", params: &[] },
    Edit { name: "no_arcfire", params: &[] },
    Edit { name: "no_elwind", params: &[] },
    Edit { name: "no_nosferatu", params: &[] },
    Edit { name: "no_tomes", params: &[] },
    Edit { name: "no_all", params: &[] },
];

// installs this file's hooks
pub fn install() {
    config::register_edits("reflet", EDITS);
    hooks::install();
    config::register_customs(*FIGHTER_KIND_REFLET, "reflet", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_REFLET, "reflet", CUSTOM_LISTS, include_str!("../../../romfs/fighter/reflet/param/vl.prcxml"));
    let agent = &mut config::agent("reflet");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    elwind::install();
    gigafire::install();
    thunder::install();
}