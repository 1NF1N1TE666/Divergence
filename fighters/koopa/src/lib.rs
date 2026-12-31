#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Bowser's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod breath;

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
    Custom { name: "Fire Shot", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Fire Roar", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Fire Fang", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Fireball Cannon", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Dash Slam", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Dash Slash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Flying Fortress", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Sliding Fortress", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Turbulent Bomb", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Slip Bomb", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Star Bomb", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Crushing Bomb", special: Special::Down, number: 5, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_breath", Special::Neutral),
];

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_KOOPA, "koopa", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_KOOPA, "koopa", CUSTOM_LISTS, include_str!("../../../romfs/fighter/koopa/param/vl.prcxml"));
    let agent = &mut config::agent("koopa");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    breath::install();
}