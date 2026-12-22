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
use config::{Edit, Param};

const EDITS: &[Edit] = &[
    Edit { name: "max_witch_time", params: &[
        (smash::hash40("param_special_lw"), smash::hash40("base_slow_frame_used_cost"), Param::Float(0.0)),
        (smash::hash40("param_special_lw"), smash::hash40("base_slow_frame_success_cost"), Param::Float(0.0)),
    ] },
];

pub fn install() {
    config::register_edits("bayonetta", EDITS);
    let agent = &mut config::agent("bayonetta");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}