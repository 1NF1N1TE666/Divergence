#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod params;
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
    Edit { name: "max_witch_time", params: &[] },
    Edit { name: "min_witch_time", params: &[] },
];

pub fn install() {
    config::register_edits("bayonetta", EDITS);
    config::register_param_override(*FIGHTER_KIND_BAYONETTA, params::witch_time_params);
    let agent = &mut config::agent("bayonetta");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}