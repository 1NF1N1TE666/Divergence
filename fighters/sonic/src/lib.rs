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
use config::{Custom, Special};

const CUSTOMS: &[Custom] = &[
    Custom { name: "Stomp", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Surprise Attack", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Hammer Spin Dash", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Burning Spin Dash", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Double Spring", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Springing Headbutt", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Auto-Spin Charge", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Gravitational Charge", special: Special::Down, number: 3, statuses: None },
];

const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_gimmickjump", Special::Up),
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_SONIC, "sonic", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_SONIC, "sonic", CUSTOM_LISTS, include_str!("../../../romfs/fighter/sonic/param/vl.prcxml"));
    config::register_param_override(*FIGHTER_KIND_SONIC, params::spin_charge_params);
    let article = &mut config::agent("sonic_gimmickjump");
    acmd::install_gimmickjump(article);
    article.install();
    let agent = &mut config::agent("sonic");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}