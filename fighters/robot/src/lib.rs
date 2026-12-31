#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
mod beam;
pub mod hooks;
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
use config::{Custom, Edit, Special};

const EDITS: &[Edit] = &[
    Edit { name: "perma_fuel", params: &[] },
];

// R.O.B.'s Sm4sh customs. the gyro's and Reflector Arm's own parts are in hooks.rs, the beams' in beam/
const CUSTOMS: &[Custom] = &[
    Custom { name: "Wide-Angle Beam", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Infinite Robo Beam", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Reflector Arm", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Backward Arm Rotor", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Robo Rocket", special: Special::Up, number: 2, statuses: None },
    Custom { name: "High-Speed Burner", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Fire Gyro", special: Special::Down, number: 2, statuses: Some(status::gyro_hold) },
    Custom { name: "Slip Gyro", special: Special::Down, number: 3, statuses: Some(status::gyro_hold) },
];

// the vl.prcxml rows the customs switch, past the ones the game switches by itself
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_beam", Special::Neutral),
];

pub fn install() {
    config::register_edits("robot", EDITS);
    config::register_customs(*FIGHTER_KIND_ROBOT, "robot", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_ROBOT, "robot", CUSTOM_LISTS, include_str!("../../../romfs/fighter/robot/param/vl.prcxml"));
    beam::install();
    hooks::install();
    let agent = &mut config::agent("robot");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}