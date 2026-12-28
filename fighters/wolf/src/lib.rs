#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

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
    Custom { name: "Fast Fire Bird", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Distant Fire Bird", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Twisting Fox", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Accele-Reflector", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Big Reflector", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Reflector Void", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Amplifying Reflector", special: Special::Down, number: 5, statuses: None },
];

// the lists a custom reads from romfs vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_reflector", Special::Down),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_WOLF, "wolf", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_WOLF, "wolf", CUSTOM_LISTS, include_str!("../../../romfs/fighter/wolf/param/vl.prcxml"));
    let agent = &mut config::agent("wolf");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}