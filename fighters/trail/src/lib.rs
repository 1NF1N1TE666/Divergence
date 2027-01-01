#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod params;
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
use config::{Custom, Param, Special, Stance};

// the counters of Greninja, Ike, Little Mac and Marth
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Counterattack", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Counterattack", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Counterattack", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Counterattack", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Counterattack", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Counterattack", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Counterattack", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Counterattack", special: Special::Down, number: 9, statuses: None },
];

// the list a custom reads from romfs vl.prcxml: the game's own number is a stance here
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_special_lw", Special::Down),
];

// the spells are the game's numbers: Firaga 0, Blizzaga 1, Thundaga 2
const STANCES: &[Stance] = &[
    Stance { number: 1, custom: 1, params: params::BLIZZAGA },
    Stance { number: 2, custom: 1, params: params::THUNDAGA },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_TRAIL, "trail", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_TRAIL, "trail", CUSTOM_LISTS, include_str!("../../../romfs/fighter/trail/param/vl.prcxml"));
    config::stance_params(*FIGHTER_KIND_TRAIL, STANCES);
    let agent = &mut config::agent("trail");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}