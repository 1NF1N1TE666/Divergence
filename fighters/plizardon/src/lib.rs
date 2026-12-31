#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod breath;
mod explosion;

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
    Custom { name: "Fire Fang", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Fireball Cannon", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Flamethrower Shot", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Flamethrower Roar", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Blast Burn", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Dragon Rush", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Fly High", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Power Fly", special: Special::Up, number: 3, statuses: None },
];

// the lists a custom reads from romfs vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_breath", Special::Neutral),
    ("param_explosion", Special::Side),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_PLIZARDON, "plizardon", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_PLIZARDON, "plizardon", CUSTOM_LISTS, include_str!("../../../romfs/fighter/plizardon/param/vl.prcxml"));
    breath::install();
    explosion::install();
    let agent = &mut config::agent("plizardon");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}