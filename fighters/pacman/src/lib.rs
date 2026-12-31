#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod hooks;
mod trampoline;
mod firehydrant;
mod firehydrantwater;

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

// Pac-Man's Sm4sh customs. his fruits' part is in hooks.rs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Freaky Fruit", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Lazy Fruit", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Distant Power Pellet", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Enticing Power Pellet", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Power Pac-Jump", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Meteor Trampoline", special: Special::Up, number: 3, statuses: None },
    Custom { name: "On-Fire Hydrant", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Dire Hydrant", special: Special::Down, number: 3, statuses: None },
];

// installs this fighter's scripts, customs, articles and hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_PACMAN, "pacman", CUSTOMS);
    let agent = &mut config::agent("pacman");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    trampoline::install();
    firehydrant::install();
    firehydrantwater::install();
    hooks::install();
}