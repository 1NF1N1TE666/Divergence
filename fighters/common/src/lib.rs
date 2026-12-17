#![deny(deprecated)]
#![allow(unused)]
#![allow(unused_macros)]
#![allow(non_snake_case)]
#![allow(improper_ctypes)]
#![allow(static_mut_refs)]
// Common fighter code: function hooks, general statuses, opff and the modes shared by every fighter
use smash::app::lua_bind::*;
use smash::lua2cpp::{*, L2CFighterCommon};
use smash::lib::{*, lua_const::*};
use smash::phx::*;
use smash::app::*;
use smash::app;
use smash::hash40;
use crate::{
    *,
    ext::*,
    consts::*,
};
use smashline::*;


pub mod opff;
pub mod general_statuses;
pub mod function_hooks;
pub mod divergent_variants;
pub mod mode_inputs;
pub mod modes;

// installs every common system and hook
pub fn install() {
    opff::install();
    general_statuses::install();
    function_hooks::install();
    divergent_variants::install();
    mode_inputs::install();
    modes::install();
}