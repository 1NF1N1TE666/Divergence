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
    Edit { name: "perma_mana", params: &[] },
    Edit { name: "no_mana", params: &[] },
    Edit { name: "perma_oomph", params: &[] },
    Edit { name: "perma_psych_up", params: &[] },
    Edit { name: "perma_acceleratle", params: &[] },
    Edit { name: "perma_bounce", params: &[] },
    Edit { name: "perma_crit", params: &[] },
];

pub fn install() {
    config::register_edits("brave", EDITS);
    hooks::install();
    let agent = &mut config::agent("brave");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}