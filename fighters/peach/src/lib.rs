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
use config::Edit;

const EDITS: &[Edit] = &[
    Edit { name: "perma_float", params: &[] },
];

pub fn install() {
    config::register_edits("peach", EDITS);
    config::register_param_override(*FIGHTER_KIND_PEACH, crate::fighters::common::modes::float::float_params);
    let agent = &mut config::agent("peach");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}