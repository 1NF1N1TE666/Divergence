#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod needle;
mod fusin;
mod hooks;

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

// Sheik's Sm4sh customs. the grenade's part is in hooks.rs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Penetrating Needles", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Paralyzing Needle", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Gravity Grenade", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Skimming Grenade", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Gale", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Abyss", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Jellyfish", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Pisces", special: Special::Down, number: 3, statuses: None },
];

// the lists the game doesn't read by the custom's number itself
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_needle", Special::Neutral),
];

// installs this fighter's scripts, customs, articles and hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_SHEIK, "sheik", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_SHEIK, "sheik", CUSTOM_LISTS, include_str!("../../../romfs/fighter/sheik/param/vl.prcxml"));
    let agent = &mut config::agent("sheik");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    needle::install();
    fusin::install();
    hooks::install();
}
