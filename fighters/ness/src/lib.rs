#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod pkfire;
mod pkflash;
mod pkthunder;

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

// Ness's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Rising PK Flash", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "PK Freeze", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "PK Bonfire", special: Special::Side, number: 2, statuses: None },
    Custom { name: "PK Fire Burst", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Lasting PK Thunder", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Rolling PK Thunder", special: Special::Up, number: 3, statuses: None },
    Custom { name: "PSI Vacuum", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Forward PSI Magnet", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_pkflash", Special::Neutral),
    ("param_pkfire", Special::Side),
    ("param_pkthunder", Special::Up),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_NESS, "ness", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_NESS, "ness", CUSTOM_LISTS, include_str!("../../../romfs/fighter/ness/param/vl.prcxml"));
    let agent = &mut config::agent("ness");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    pkfire::install();
    pkflash::install();
    pkthunder::install();
}
