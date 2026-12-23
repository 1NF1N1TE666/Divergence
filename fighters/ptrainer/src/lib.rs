#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod hooks;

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
    Edit { name: "mon_lock", params: &[] },
];

pub fn install() {
    config::register_edits("ptrainer", EDITS);
    hooks::install();
}
