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
use config::{Custom, Edit, Param, Special};

const CUSTOMS: &[Custom] = &[
    Custom { name: "Flaming Straight Lunge", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Close Combat", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Stunning Straight Lunge", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Unyielding Blade", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Grounding Blow", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Guard Breaker", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Tornado Uppercut", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Rising Smash", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Compact Counter", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Dash Counter", special: Special::Down, number: 3, statuses: None },
];

const EDITS: &[Edit] = &[
    Edit { name: "perma_ko", params: &[] },
    // the meter only fills by these shares of the damage dealt and taken
    Edit { name: "no_ko", params: &[
        (hash40("param_special_n"), hash40("special_n_atk_damage_mul_"), Param::Float(0.0)),
        (hash40("param_special_n"), hash40("special_n_hit_damage_mul_"), Param::Float(0.0)),
    ] },
];

pub fn install() {
    config::register_edits("littlemac", EDITS);
    config::register_customs(*FIGHTER_KIND_LITTLEMAC, "littlemac", CUSTOMS);
    let agent = &mut config::agent("littlemac");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}