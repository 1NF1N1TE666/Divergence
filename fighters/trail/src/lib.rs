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
use config::{Param, Stance};

// the spells are the game's numbers: Firaga 0, Blizzaga 1, Thundaga 2
const STANCES: &[Stance] = &[
    Stance { number: 1, custom: 1, params: params::BLIZZAGA },
    Stance { number: 2, custom: 1, params: params::THUNDAGA },
];

pub fn install() {
    config::stance_params(*FIGHTER_KIND_TRAIL, STANCES);
    let agent = &mut config::agent("trail");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}