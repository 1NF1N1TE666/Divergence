#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod can;
mod clay;
mod gunman;
mod gunmanbullet;
mod reticle;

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

// Duck Hunt's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "High-Explosive Shot", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Zigzag Shot", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Rising Clay", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Clay Break", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Duck Jump Snag", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Super Duck Jump", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Quick Draw Aces", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Mega Gunman", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_can", Special::Neutral),
    ("param_clay", Special::Side),
    ("param_gunman", Special::Down),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_DUCKHUNT, "duckhunt", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_DUCKHUNT, "duckhunt", CUSTOM_LISTS, include_str!("../../../romfs/fighter/duckhunt/param/vl.prcxml"));
    let agent = &mut config::agent("duckhunt");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    can::install();
    clay::install();
    gunman::install();
    gunmanbullet::install();
    reticle::install();
}