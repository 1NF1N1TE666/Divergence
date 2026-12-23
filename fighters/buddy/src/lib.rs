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
    Edit { name: "perma_wonder", params: &[] },
    Edit { name: "no_wonder", params: &[] },
];

pub fn install() {
    config::register_edits("buddy", EDITS);
    let agent = &mut config::agent("buddy");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}