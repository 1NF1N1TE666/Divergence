#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod decisive;
pub mod hooks;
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

// claude code: with customs on its slot ([bases]), Monado Arts runs Sm4sh's stats (status::sm4sh_arts) and its two Sm4sh
// customs: Decisive (longer, stronger arts that can't be switched or cancelled) and Hyper (short, extreme arts)
const CUSTOMS: &[Custom] = &[
    Custom { name: "Decisive Monado Arts", special: Special::Neutral, number: 2, statuses: None },
    Custom { name: "Hyper Monado Arts", special: Special::Neutral, number: 3, statuses: None },
    Custom { name: "Back Slash Leap", special: Special::Side, number: 2, statuses: None },
    Custom { name: "Back Slash Charge", special: Special::Side, number: 3, statuses: None },
    Custom { name: "Advancing Air Slash", special: Special::Up, number: 2, statuses: None },
    Custom { name: "Mighty Air Slash", special: Special::Up, number: 3, statuses: None },
    Custom { name: "Dash Vision", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Power Vision", special: Special::Down, number: 3, statuses: None },
];

const EDITS: &[Edit] = &[
    Edit { name: "perma_jump", params: &[] },
    Edit { name: "perma_speed", params: &[] },
    Edit { name: "perma_shield", params: &[] },
    Edit { name: "perma_buster", params: &[] },
    Edit { name: "perma_smash", params: &[] },
    Edit { name: "perma_all", params: &[] },
];

// installs this fighter's customs, params and scripts
pub fn install() {
    config::register_edits("shulk", EDITS);
    config::register_customs(*FIGHTER_KIND_SHULK, "shulk", CUSTOMS);
    status::install_params();
    decisive::install();
    hooks::install();
    let agent = &mut config::agent("shulk");
    acmd::install(agent);
    status::install(agent);
    agent.install();
}