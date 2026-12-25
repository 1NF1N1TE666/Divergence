#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod phantom_log;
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
use config::{Custom, Special};

// Zelda's ported Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Nayru's Rejection", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Nayru's Passion", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Din's Flare", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Din's Blaze", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Farore's Squall", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Farore's Windfall", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Phantom Breaker", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Phantom Strike", special: Special::Down, number: 3, statuses: None },
];

// param lists whose custom rows come from vl.prcxml
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_special_n", Special::Neutral),
    ("param_reflector", Special::Neutral),
    ("param_special_s", Special::Side),
    ("param_dein", Special::Side),
    ("param_dein_s", Special::Side),
    ("param_special_hi", Special::Up),
    ("param_special_lw", Special::Down),
    ("param_phantom", Special::Down),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_ZELDA, "zelda", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_ZELDA, "zelda", CUSTOM_LISTS, include_str!("../../../romfs/fighter/zelda/param/vl.prcxml"));
    let agent = &mut config::agent("zelda");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    phantom_log::install();
    agent.install();
}