#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
pub mod blaster_bullet;
pub mod illusion;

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
    Custom { name: "Explosive Blaster", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Burst Blaster", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Impact Blaster", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Charge Blaster", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Falco Phase", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Falco Charge", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Falco Burst", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Wolf Flash", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Fast Fire Bird", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Distant Fire Bird", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Flying Bird", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Twisting Bird", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Accele-Reflector", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Reflector Void", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Big Reflector", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Amplifying Reflector", special: Special::Down, number: 5, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_blaster_bullet", Special::Neutral),
    ("param_reflector", Special::Down),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_FALCO, "falco", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_FALCO, "falco", CUSTOM_LISTS, include_str!("../../../romfs/fighter/falco/param/vl.prcxml"));
    config::register_param_override(*FIGHTER_KIND_FALCO, config::vanilla_throw_lasers);
    let agent = &mut config::agent("falco");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    blaster_bullet::install();
    illusion::install();
}
