#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod opff;
pub mod params;
mod flash;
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
use config::{Custom, Edit, Param, Special};

// the counters of Greninja, Ike, Little Mac and Marth
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Scintilla", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Scintilla", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Scintilla", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Scintilla", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Scintilla", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Scintilla", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Scintilla", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Scintilla", special: Special::Down, number: 9, statuses: None },
];

const PARAM_ONE_WINGED: u64 = 0x10f22d2b49;

// the wing comes out once Sephiroth's damage reaches a point made of these: its base, what the damage gap (ahead, then
// behind) and the stock gap add to it, and stamina's share of max HP. all 0, so it's out from the start
const EDITS: &[Edit] = &[
    Edit { name: "perma_wing", params: &[
        (PARAM_ONE_WINGED, 0x13205d8355, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x13bf8cc716, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x138381f84f, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x1488d13d50, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x14b4dc0209, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x1579d6ba67, Param::Float(0.0)),
        (PARAM_ONE_WINGED, 0x160a832ab6, Param::Float(0.0)),
    ] },
    Edit { name: "no_wing", params: &[] },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_EDGE, "edge", CUSTOMS);
    config::register_edits("edge", EDITS);
    config::register_param_override(*FIGHTER_KIND_EDGE, params::wing_params);
    let agent = &mut config::agent("edge");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    flash::install();
}
