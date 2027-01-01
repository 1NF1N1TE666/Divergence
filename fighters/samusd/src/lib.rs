#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod bomb;
mod cshot;
mod missile;
mod supermissile;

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

// Dark Samus's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Dense Charge Shot", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Melee Charge Shot", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Snaring Charge Shot", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Piercing Charge Shot", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Enriched Charge Shot", special: Special::Neutral, number: 6, statuses: None },
    Custom { name: "Sweeping Charge Shot", special: Special::Neutral, number: 7, statuses: None },
    Custom { name: "Relentless Missile", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Turbo Missile", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Screw Rush", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Apex Screw Attack", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Slip Bomb", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Mega Bomb", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_cshot", Special::Neutral),
    ("param_missile", Special::Side),
    ("param_supermissile", Special::Side),
    ("param_bomb", Special::Down),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_SAMUSD, "samusd", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_SAMUSD, "samusd", CUSTOM_LISTS, include_str!("../../../romfs/fighter/samusd/param/vl.prcxml"));
    let agent = &mut config::agent("samusd");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    bomb::install();
    cshot::install();
    missile::install();
    supermissile::install();
}