#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;

// articles
mod paralyzer_bullet;
mod whip;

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

// Sm4sh customs; Plasma Whip keeps Ultimate's hold variant, so side B has no custom 3
const CUSTOMS: &[Custom] = &[
    Custom { name: "Blast Shot", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Electromagnetic Net", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Stagnant Paralyzer", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Shifting Paralyzer", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Plasma Dash", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Impact Kick", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Lateral Kick", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Shooting Star Flip Kick", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Low Flip", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_paralyzer_bullet", Special::Neutral),
];

// installs this fighter's customs and scripts
pub fn install() {
    config::register_customs(*FIGHTER_KIND_SZEROSUIT, "szerosuit", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_SZEROSUIT, "szerosuit", CUSTOM_LISTS, include_str!("../../../romfs/fighter/szerosuit/param/vl.prcxml"));
    let agent = &mut config::agent("szerosuit");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    paralyzer_bullet::install();
    whip::install();
}