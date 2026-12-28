#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]
// Palutena: Sm4sh custom specials (Explosive Flame, Reflect Barrier, Angelic Missile,
// Super Speed, Jump Glide, Rocket Jump, Lightweight, Celestial Firework) and their articles

pub mod acmd;
pub mod opff;
pub mod status;

// articles

mod firework;
mod reflectionboard;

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

// claude code: with customs on its slot ([bases]), Sm4sh's layout: Explosive Flame on neutral,
// Reflect Barrier, Angelic Missile and Super Speed on side, Jump Glide and Rocket Jump on up, Lightweight and Celestial Firework on down. Counter
// loses its reflect there, since Reflect Barrier has it. Slots without one stay Ultimate's
const CUSTOMS: &[Custom] = &[
    Custom { name: "Explosive Flame", special: Special::Neutral, number: 2, statuses: Some(status::special_n::explosive_flame) },
    Custom { name: "Reflect Barrier", special: Special::Side, number: 1, statuses: Some(status::special_s::reflect_barrier) },
    Custom { name: "Angelic Missile", special: Special::Side, number: 2, statuses: Some(status::angelic_missile::angelic_missile) },
    Custom { name: "Floating Missile", special: Special::Side, number: 3, statuses: Some(status::angelic_missile::angelic_missile) },
    Custom { name: "Super Speed", special: Special::Side, number: 4, statuses: Some(status::super_speed::super_speed) },
    Custom { name: "Quick Missile", special: Special::Side, number: 5, statuses: Some(status::angelic_missile::angelic_missile) },
    Custom { name: "Jump Glide", special: Special::Up, number: 2, statuses: Some(status::jump_glide::jump_glide) },
    Custom { name: "Rocket Jump", special: Special::Up, number: 3, statuses: Some(status::rocket_jump::rocket_jump) },
    Custom { name: "Lightweight", special: Special::Down, number: 2, statuses: Some(status::lightweight::lightweight) },
    Custom { name: "Celestial Firework", special: Special::Down, number: 3, statuses: Some(status::celestial_firework::celestial_firework) },
];

pub const VOICE_S2: &str = "vc_palutena_special_s02";
pub const VOICE_S3: &str = "vc_palutena_special_s04";
pub const VOICE_HI2: &str = "vc_palutena_special_h03";
pub const VOICE_HI3: &str = "vc_palutena_special_h04";
pub const VOICE_LW2: &str = "vc_palutena_special_final01_sm4sh";
pub const VOICE_LW3: &str = "vc_palutena_special_l03";

// plays a Sm4sh voice line
pub unsafe fn sm4sh_voice(agent: &mut L2CAgentBase, line: &str) {
    PLAY_SE(agent, Hash40::new(line));
}

// installs this file's hooks
pub fn install() {
    config::register_customs(*FIGHTER_KIND_PALUTENA, "palutena", CUSTOMS);
    status::special_s::install();
    let agent = &mut config::agent("palutena");
    acmd::install(agent);
    opff::install(agent);
    status::install(agent);
    agent.install();
    firework::install();
    reflectionboard::install();
}