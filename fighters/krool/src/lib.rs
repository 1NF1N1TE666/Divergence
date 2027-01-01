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
use fighters::common::function_hooks::reflected_hits::{self, ReflectedHit};

// the counters of Greninja, Ike, Little Mac and Marth
const CUSTOMS: &[Custom] = &[
    Custom { name: "Exploding Gut Check", special: Special::Down, number: 2, statuses: None },
    Custom { name: "Ambush Gut Check", special: Special::Down, number: 3, statuses: None },
    Custom { name: "Paralyzing Gut Check", special: Special::Down, number: 4, statuses: None },
    Custom { name: "Smash Gut Check", special: Special::Down, number: 5, statuses: None },
    Custom { name: "Compact Gut Check", special: Special::Down, number: 6, statuses: None },
    Custom { name: "Dash Gut Check", special: Special::Down, number: 7, statuses: None },
    Custom { name: "Easy Gut Check", special: Special::Down, number: 8, statuses: None },
    Custom { name: "Iai Gut Check", special: Special::Down, number: 9, statuses: None },
];

pub fn install() {
    config::register_customs(*FIGHTER_KIND_KROOL, "krool", CUSTOMS);
    // Paralyzing Gut Check's own blow, for the projectiles it reflects
    reflected_hits::register(ReflectedHit {
        owner: *FIGHTER_KIND_KROOL,
        special: Special::Down,
        number: 4,
        statuses: vec![*FIGHTER_STATUS_KIND_SPECIAL_LW, *FIGHTER_KROOL_STATUS_KIND_SPECIAL_LW_HIT, *FIGHTER_KROOL_STATUS_KIND_SPECIAL_LW_TURN],
        power: 1.333,
        angle: 80,
        kbg: 46,
        fkb: 0,
        bkb: 56,
        attr: hash40("collision_attr_paralyze"),
        sound_attr: smash_rs::app::CollisionSoundAttr::Kick
    });
    let agent = &mut config::agent("krool");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
}