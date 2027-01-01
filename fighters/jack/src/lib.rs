#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

pub mod acmd;
pub mod hooks;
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
use config::{Custom, Edit, Param, Special, Stance};
use fighters::common::function_hooks::reflected_hits::{self, ReflectedHit};

// the counters of Greninja, Ike, Little Mac and Marth
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Guard", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Guard", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Guard", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Guard", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Guard", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Guard", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Guard", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Guard", special: Special::Down, number: 9, statuses: None },
];

// the list a custom reads from romfs vl.prcxml: the game's own number is a stance here
const CUSTOM_LISTS: &[(&str, Special)] = &[
    ("param_special_lw", Special::Down),
];

const EDITS: &[Edit] = &[
    Edit { name: "perma_arsene", params: &[] },
    // what losing a stock adds, written straight into the gauge
    Edit { name: "no_arsene", params: &[(hash40("param_private"), hash40("rebel_gauge_add_dead"), Param::Float(0.0))] },
];

// Arsene is the game's number 1
const STANCES: &[Stance] = &[
    Stance { number: 1, custom: 1, params: params::ARSENE },
    Stance { number: 1, custom: 2, params: params::EXPLODING },
    Stance { number: 1, custom: 3, params: params::AMBUSH },
    Stance { number: 1, custom: 4, params: params::PARALYZING },
    Stance { number: 1, custom: 5, params: params::SMASH },
    Stance { number: 1, custom: 6, params: params::COMPACT },
    Stance { number: 1, custom: 7, params: params::DASH },
    Stance { number: 1, custom: 8, params: params::EASY },
    Stance { number: 1, custom: 9, params: params::IAI },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_JACK, "jack", CUSTOMS);
    config::custom_params(*FIGHTER_KIND_JACK, "jack", CUSTOM_LISTS, include_str!("../../../romfs/fighter/jack/param/vl.prcxml"));
    config::stance_params(*FIGHTER_KIND_JACK, STANCES);
    config::register_edits("jack", EDITS);
    // Paralyzing Guard's own blow, for the projectiles it reflects
    reflected_hits::register(ReflectedHit {
        owner: *FIGHTER_KIND_JACK,
        special: Special::Down,
        number: 4,
        statuses: vec![*FIGHTER_STATUS_KIND_SPECIAL_LW, *FIGHTER_JACK_STATUS_KIND_SPECIAL_LW2_REFLECTOR],
        power: 1.333,
        angle: 80,
        kbg: 42,
        fkb: 0,
        bkb: 50,
        attr: hash40("collision_attr_paralyze"),
        sound_attr: smash_rs::app::CollisionSoundAttr::Fire
    });
    hooks::install();
    let agent = &mut config::agent("jack");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}