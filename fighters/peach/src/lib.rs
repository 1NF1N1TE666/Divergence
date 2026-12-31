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
use config::{Custom, Edit, Special};

// Peach's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Sleepy Toad", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Grumpy Toad", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Flower Bomber", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Flying Bomber", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Parasol High Jump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Light Parasol", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Light Veggie", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Heavy Veggie", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_peachdaikon", Special::Down),
];

const EDITS: &[Edit] = &[
    Edit { name: "perma_float", params: &[] },
];

pub fn install() {
    config::register_edits("peach", EDITS);
    config::register_param_override(*FIGHTER_KIND_PEACH, crate::fighters::common::modes::float::float_params);
    config::register_customs(*FIGHTER_KIND_PEACH, "peach", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_PEACH, "peach", CUSTOM_LISTS, include_str!("../../../romfs/fighter/peach/param/vl.prcxml"));
    let agent = &mut config::agent("peach");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    hooks::install();
}