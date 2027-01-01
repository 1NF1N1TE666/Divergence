#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod hooks;
pub mod opff;
pub mod status;
// articles
mod auraball;
mod qigong;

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
use config::{Custom, Edit, Special};

const CUSTOMS: &[Custom] = &[
    Custom { name: "Snaring Aura Sphere", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Piercing Aura Sphere", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Dense Aura Sphere", special: Special::Neutral, number: 4, statuses: None },
    Custom { name: "Melee Aura Sphere", special: Special::Neutral, number: 5, statuses: None },
    Custom { name: "Enriched Aura Sphere", special: Special::Neutral, number: 6, statuses: None },
    Custom { name: "Sweeping Aura Sphere", special: Special::Neutral, number: 7, statuses: None },
    Custom { name: "Advancing Force Palm", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Long-Distance Force Palm", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Ride the Wind", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Extreme Speed Attack", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Glancing Counter", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Stunning Double Team", special: Special::Down, number: 3, statuses: Some(status::special_lw::stunning_double_team) },
];

// lists the customs change besides their own param_special_*
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_auraball", Special::Neutral),
    ("param_qigong", Special::Side),
];

const EDITS: &[Edit] = &[
    Edit { name: "min_aura", params: &[] },
];

pub fn install() {
    config::register_edits("lucario", EDITS);
    hooks::install();
    config::register_customs(*FIGHTER_KIND_LUCARIO, "lucario", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_LUCARIO, "lucario", CUSTOM_LISTS, include_str!("../../../romfs/fighter/lucario/param/vl.prcxml"));
    let agent = &mut config::agent("lucario");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    auraball::install();
    qigong::install();
}