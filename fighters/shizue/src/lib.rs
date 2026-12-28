#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod balloon;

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
    Custom { name: "Extreme Balloon Trip", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Balloon High Jump", special: Special::Up, number: 3, statuses: None },
];

// the lists a custom reads from romfs vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_balloon", Special::Up),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_SHIZUE, "shizue", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_SHIZUE, "shizue", CUSTOM_LISTS, include_str!("../../../romfs/fighter/shizue/param/vl.prcxml"));
    let agent = &mut config::agent("shizue");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    balloon::install();
}