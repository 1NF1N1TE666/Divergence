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
use config::Edit;

const EDITS: &[Edit] = &[
    Edit { name: "perma_none", params: &[] },
    Edit { name: "perma_wood", params: &[] },
    Edit { name: "perma_stone", params: &[] },
    Edit { name: "perma_iron", params: &[] },
    Edit { name: "perma_gold", params: &[] },
    Edit { name: "perma_diamond", params: &[] },
    Edit { name: "perma_materials", params: &[] },
    Edit { name: "no_materials", params: &[] },
];

pub fn install() {
    config::register_edits("pickel", EDITS);
    hooks::install();
    let agent = &mut config::agent("pickel");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}