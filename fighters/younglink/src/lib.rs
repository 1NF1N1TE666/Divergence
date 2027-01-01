#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod hooks;
mod bowarrow;
mod boomerang;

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

// customs crossed from Toon Link (2 and 3) and Link (4 and 5)
const CUSTOMS: &[Custom] = &[
    Custom { name: "Fire Arrow", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Piercing Arrow", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Power Bow", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Quickfire Bow", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Floating Boomerang", special: Special::Side, number: 2, statuses: None },
    Custom { name: "High-Speed Boomerang", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Gale Boomerang", special: Special::Side, number: 4, statuses: None },
    Custom { name: "Ripping Boomerang", special: Special::Side, number: 5, statuses: None },
    Custom { name: "Sliding Spin Attack", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Flying Spin Attack", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Shocking Spin", special: Special::Up, number: 4, statuses: None },
    Custom { name: "Whirling Leap", special: Special::Up, number: 5, statuses: None },
    Custom { name: "Time Bomb", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Short-Fuse Bomb", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Giant Bomb", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Meteor Bomb", special: Special::Down, number: 5, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_bowarrow", Special::Neutral),
    ("param_boomerang", Special::Side),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_YOUNGLINK, "younglink", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_YOUNGLINK, "younglink", CUSTOM_LISTS, include_str!("../../../romfs/fighter/younglink/param/vl.prcxml"));
    let agent = &mut config::agent("younglink");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    bowarrow::install();
    boomerang::install();
    hooks::install();
}