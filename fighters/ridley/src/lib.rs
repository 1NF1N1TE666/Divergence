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
    Custom { name: "Fast Wing Blitz", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Distant Wing Blitz", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Twisting Wing Blitz", special: Special::Up, number: 4, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_RIDLEY, "ridley", CUSTOMS);
    let agent = &mut config::agent("ridley");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}