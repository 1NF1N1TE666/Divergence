#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Villager's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod clayrocket;
mod tree;
mod balloon;
mod sprinkling_water;
mod sprout;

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
    Custom { name: "Garden", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Pocket Plus", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Liftoff Lloid", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Pushy Lloid", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Extreme Balloon Trip", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Balloon High Jump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Timber Counter", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Super Timber", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_clayrocket", Special::Side),
    ("param_balloon", Special::Up),
    ("param_sprout", Special::Down),
    ("param_sprinkling_water", Special::Down),
    ("param_tree", Special::Down),
];

// Sm4sh's article size command (Pushy Lloid 1.3, Super Timber 1.6, Timber Counter sprout/tree 1.2, Extreme balloons 1.1)
pub unsafe fn set_scale(agent: &mut L2CAgentBase, scale: f32) {
    PostureModule::set_scale(agent.module_accessor, scale, false);
}

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_MURABITO, "murabito", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_MURABITO, "murabito", CUSTOM_LISTS, include_str!("../../../romfs/fighter/murabito/param/vl.prcxml"));
    let agent = &mut config::agent("murabito");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    clayrocket::install();
    tree::install();
    balloon::install();
    sprinkling_water::install();
    sprout::install();
}