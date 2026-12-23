#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod hooks;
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
use config::{Edit, Param};

const EDITS: &[Edit] = &[
    Edit { name: "perma_arsene", params: &[] },
    // what losing a stock adds, written straight into the gauge
    Edit { name: "no_arsene", params: &[(hash40("param_private"), hash40("rebel_gauge_add_dead"), Param::Float(0.0))] },
];

pub fn install() {
    config::register_edits("jack", EDITS);
    hooks::install();
    let agent = &mut config::agent("jack");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}