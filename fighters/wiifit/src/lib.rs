#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod hooks;
mod sunbullet;
mod hulahoop;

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

// Wii Fit Trainer's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Enriched Sun Salutation", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Sweeping Sun Salutation", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Snaring Sun Salutation", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Piercing Sun Salutation", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Dense Sun Salutation", special: Special::Neutral, number: 6, statuses: None },
    Custom { name: "Melee Sun Salutation", special: Special::Neutral, number: 7, statuses: None },
    Custom { name: "Huge Header", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Weighted Header", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Jumbo Hoop", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Hoop Hurricane", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Volatile Breathing", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Steady Breathing", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_sunbullet", Special::Neutral),
    ("param_hulahoop", Special::Up),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_WIIFIT, "wiifit", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_WIIFIT, "wiifit", CUSTOM_LISTS, include_str!("../../../romfs/fighter/wiifit/param/vl.prcxml"));
    let agent = &mut config::agent("wiifit");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    sunbullet::install();
    hooks::install();
    hulahoop::install();
}