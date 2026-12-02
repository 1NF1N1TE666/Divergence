#![deny(deprecated)]
#![allow(unused)]
#![allow(non_snake_case)]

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

// claude code: with a [customs.palutena] slot, Sm4sh's layout: Explosive Flame and Heavenly Light on neutral,
// Reflect Barrier, Angelic Missile and Super Speed on side, Jump Glide and Rocket Jump on up, Lightweight and Celestial Firework on down. Slots without one stay Ultimate's
const CUSTOMS: &[Custom] = &[
    Custom { name: "Explosive Flame", special: Special::Neutral, number: 2, statuses: Some(status::special_n::explosive_flame) },
    Custom { name: "Heavenly Light", special: Special::Neutral, number: 3, statuses: Some(status::special_n::heavenly_light) },
    Custom { name: "Reflect Barrier", special: Special::Side, number: 1, statuses: Some(status::special_s::reflect_barrier) },
    Custom { name: "Angelic Missile", special: Special::Side, number: 2, statuses: Some(status::angelic_missile::angelic_missile) },
    Custom { name: "Super Speed", special: Special::Side, number: 3, statuses: Some(status::super_speed::super_speed) },
    Custom { name: "Jump Glide", special: Special::Up, number: 2, statuses: Some(status::jump_glide::jump_glide) },
    Custom { name: "Rocket Jump", special: Special::Up, number: 3, statuses: Some(status::rocket_jump::rocket_jump) },
    Custom { name: "Lightweight", special: Special::Down, number: 2, statuses: Some(status::lightweight::lightweight) },
    Custom { name: "Celestial Firework", special: Special::Down, number: 3, statuses: Some(status::celestial_firework::celestial_firework) },
];

// claude code: one voice line per custom, played every time (Grant, 2026-12-02: the weighted Sm4sh seq rolls mixed in
// shared grunts 002/003 and Counter's special_l01, so lines repeated across moves). Each is the custom's own top line in
// Sm4sh soundseq_Palutena.sqb. The seq ids read from the Sm4sh scripts have c2 and c3 swapped inside each slot (Grant's
// ear, round 4: Missile played Super Speed's line, Glide and Rocket swapped, Lightweight played Firework's), like the
// H2/H3 SE names. By ear: N3 0x09 (N02), S2 0x0D (S02), S3 0x0E (S04), Hi2 0x0C (H03), Hi3 0x0B (H04), Lw2 0x12 (final01,
// Sm4sh's copy: Ult final01 stayed silent from PLAY_SE), Lw3 0x11 (L03). Missing lines live in romfs vc_palutena
pub const VOICE_N3: &str = "vc_palutena_special_n01_sm4sh";
pub const VOICE_S2: &str = "vc_palutena_special_s02";
pub const VOICE_S3: &str = "vc_palutena_special_s04";
pub const VOICE_HI2: &str = "vc_palutena_special_h03";
pub const VOICE_HI3: &str = "vc_palutena_special_h04";
pub const VOICE_LW2: &str = "vc_palutena_special_final01_sm4sh";
pub const VOICE_LW3: &str = "vc_palutena_special_l03";

pub unsafe fn sm4sh_voice(agent: &mut L2CAgentBase, line: &str) {
    PLAY_SE(agent, Hash40::new(line));
}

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