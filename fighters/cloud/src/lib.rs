#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod hooks;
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
use config::{Edit, Param, Stance};

const EDITS: &[Edit] = &[
    Edit { name: "perma_limit", params: &[] },
    Edit { name: "no_limit", params: &[] },
];

// Limit is the game's number 1
const STANCES: &[Stance] = &[
    Stance { number: 1, custom: 1, params: params::LIMIT },
];

pub fn install() {
    config::stance_params(*FIGHTER_KIND_CLOUD, STANCES);
    config::register_edits("cloud", EDITS);
    hooks::install();
    let agent = &mut config::agent("cloud");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}