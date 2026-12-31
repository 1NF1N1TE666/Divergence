#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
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

// Meta Knight's Sm4sh customs
const CUSTOMS: &[Custom] = &[
    Custom { name: "Entangling Tornado", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Dreadful Tornado", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "High-Speed Drill", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Shieldbreaker Drill", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Blade Coaster", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Lazy Shuttle Loop", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Shield Piercer", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Stealth Smasher", special: Special::Down, number: 3, statuses: None },
];

// installs this fighter's scripts and customs
pub fn install() {
    config::register_customs(*FIGHTER_KIND_METAKNIGHT, "metaknight", CUSTOMS);
    let agent = &mut config::agent("metaknight");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}