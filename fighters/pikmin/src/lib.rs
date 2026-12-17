#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod params;
mod pikmin;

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
    Custom { name: "Hardy Pikmin Pluck", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Explosive Pluck", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Sticky Pikmin Throw", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Tackle Pikmin Throw", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Winged Pikmin Jump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Mighty Winged Pikmin", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Order Tackle", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Dizzy Whistle", special: Special::Down, number: 3, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_PIKMIN, "pikmin", CUSTOMS);
    config::register_param_override(*FIGHTER_KIND_PIKMIN, params::params);
    pikmin::install();
    let agent = &mut config::agent("pikmin");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}