#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod status;
mod rockbuster;
mod crashbomb;
mod leafshield;
mod rushcoil;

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
    Custom { name: "Hyper Bomb", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Shadow Blade", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Ice Slasher", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Danger Wrap", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Tornado Hold", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Beat", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Skull Barrier", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Plant Barrier", special: Special::Down, number: 3, statuses: None }
];

// the param lists of the articles, which don't follow the custom's number by themselves
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_crashbomb", Special::Side),
    ("param_rushcoil", Special::Up),
    ("param_leafshield", Special::Down)
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_ROCKMAN, "rockman", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_ROCKMAN, "rockman", CUSTOM_LISTS, include_str!("../../../romfs/fighter/rockman/param/vl.prcxml"));
    let agent = &mut config::agent("rockman");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();

    rockbuster::install();
    crashbomb::install();
    rushcoil::install();
    leafshield::install();
}
