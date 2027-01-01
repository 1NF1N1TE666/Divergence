#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod shadowball;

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

// the storable blasts of Lucario, Samus and Wii Fit Trainer on Shadow Ball
const CUSTOMS: &[Custom] = &[
    Custom { name: "Snaring Shadow Ball", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Piercing Shadow Ball", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Dense Shadow Ball", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Melee Shadow Ball", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Enriched Shadow Ball", special: Special::Neutral, number: 6, statuses: None },
    Custom { name: "Sweeping Shadow Ball", special: Special::Neutral, number: 7, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_shadowball", Special::Neutral),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_MEWTWO, "mewtwo", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_MEWTWO, "mewtwo", CUSTOM_LISTS, include_str!("../../../romfs/fighter/mewtwo/param/vl.prcxml"));
    let agent = &mut config::agent("mewtwo");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    shadowball::install();
}
