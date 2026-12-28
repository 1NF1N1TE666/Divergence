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
    Custom { name: "Lightning Punch", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Storm Punch", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Dashing Assault", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Jumping Headbutt", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Stubborn Headbutt", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Chopper Kong", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Kong Cyclone", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Focused Slap", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Hot Slap", special: Special::Down, number: 3, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_DONKEY, "donkey", CUSTOMS);
    let agent = &mut config::agent("donkey");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}