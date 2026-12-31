#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod hooks;
mod hammer;
mod finalcuttershot;
mod starmissile;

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

// Kirby's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Ice Breath", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Jumping Inhale", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Hammer Bash", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Giant Hammer", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Wave Cutter", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Upper Cutter", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Grounding Stone", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Meteor Stone", special: Special::Down, number: 3, statuses: None },
];

// lists outside param_special_*, by the special that owns them
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_starmissile", Special::Neutral),
    ("param_finalcuttershot", Special::Up),
];

// installs this fighter's scripts, customs and articles
pub fn install() {
    config::register_customs(*FIGHTER_KIND_KIRBY, "kirby", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_KIRBY, "kirby", CUSTOM_LISTS, include_str!("../../../romfs/fighter/kirby/param/vl.prcxml"));
    let agent = &mut config::agent("kirby");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    hammer::install();
    hooks::install();
    finalcuttershot::install();
    starmissile::install();
}