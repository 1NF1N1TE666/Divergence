#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

// Jigglypuff's entry point: installs the fighter and article scripts and loads the custom params.

pub mod acmd;
pub mod opff;
pub mod status;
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
use config::{Custom, Special};

const CUSTOMS: &[Custom] = &[
    Custom { name: "Relentless Rollout", special: Special::Neutral, number: 2, statuses: Some(status::special_n::relentless) },
    Custom { name: "Raging Rollout", special: Special::Neutral, number: 3, statuses: Some(status::special_n::raging) },
    Custom { name: "Shadow Strike", special: Special::Neutral, number: 4, statuses: Some(status::special_n::shadow) },
    Custom { name: "Shadow Dash", special: Special::Neutral, number: 5, statuses: Some(status::special_n::shadow_dash) },
    Custom { name: "Close Combat", special: Special::Neutral, number: 6, statuses: Some(status::special_n::close_combat) },
    Custom { name: "Unyielding Blade", special: Special::Neutral, number: 7, statuses: None },
    Custom { name: "Flaming Rollout", special: Special::Neutral, number: 8, statuses: Some(status::special_n::flaming) },
    Custom { name: "Stunning Rollout", special: Special::Neutral, number: 9, statuses: None },
    Custom { name: "Floating Rollout", special: Special::Neutral, number: 10, statuses: None },
    Custom { name: "Quick Rollout", special: Special::Neutral, number: 11, statuses: None },
    Custom { name: "Shocking Rollout", special: Special::Neutral, number: 12, statuses: Some(status::special_n::shocking) },
    Custom { name: "Heavy Rollout", special: Special::Neutral, number: 13, statuses: None },
    Custom { name: "Sideways Pound", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Pound Blitz", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Hyper Voice", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Leaping Rest", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Wakie Wakie", special: Special::Down, number: 3, statuses: None },
];

// installs this file's scripts
pub fn install() {
    config::register_customs(*FIGHTER_KIND_PURIN, "purin", CUSTOMS);
    let agent = &mut config::agent("purin");
    hooks::install();
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}