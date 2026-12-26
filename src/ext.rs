// hdr: HDR's extension traits (dynamic/src/ext.rs): the boma and fighter helpers, command
// categories and vector helpers the rest of the code calls
use crate::consts::{globals::*, vars};
use bitflags::bitflags;
use smash::app::{
    self, lua_bind::*, FighterKineticEnergyGravity, *,
};
use smash::lib::{lua_const::*, *};
use smash::lua2cpp::*;
use smash::phx::*;
use crate::VarModule;
use crate::consts::*;

#[skyline::from_offset(0x3ac560)]
pub fn get_battle_object_from_id(id: u32) -> *mut BattleObject;

pub fn get_fighter_common_from_accessor<'a>(boma: &'a mut BattleObjectModuleAccessor) -> &'a mut L2CFighterCommon {
    unsafe {
        let lua_module = *(boma as *mut BattleObjectModuleAccessor as *mut u64).add(0x190 / 8);
        std::mem::transmute(*((lua_module + 0x1D8) as *mut *mut L2CFighterCommon))
    }
}

pub trait Vec2Ext {
    fn new(x: f32, y: f32) -> Self
    where
        Self: Sized;
    fn zero() -> Self
    where
        Self: Sized;
}

pub trait Vec3Ext {
    fn new(x: f32, y: f32, z: f32) -> Self
    where
        Self: Sized;
    fn zero() -> Self
    where
        Self: Sized;
}

// claude code: room for a Vector2f the game writes. the game's is 16 bytes (it moves them in whole SIMD
// registers), smash's binding only 8, so a plain Vector2f lets the write run over whatever sits next to it on the
// stack, a return address included (wall jumps crashed on it)
#[repr(C, align(16))]
struct WideVector2f([f32; 4]);

impl WideVector2f {
    fn new(vector: &Vector2f) -> Self {
        Self([vector.x, vector.y, 0.0, 0.0])
    }

    fn as_ptr(&mut self) -> *mut Vector2f {
        self.0.as_mut_ptr() as *mut Vector2f
    }

    fn get(&self) -> Vector2f {
        Vector2f { x: self.0[0], y: self.0[1] }
    }
}

// claude code: a bone's spot in the world. the game writes 16 bytes here too, 4 more than smash's Vector3f has (throws crashed
// on it)
pub unsafe fn joint_pos(boma: *mut BattleObjectModuleAccessor, joint: Hash40, update: bool) -> Vector3f {
    let mut pos = [0.0f32; 4];
    ModelModule::joint_global_position(boma, joint, pos.as_mut_ptr() as *mut Vector3f, update);
    Vector3f{ x: pos[0], y: pos[1], z: pos[2] }
}

// where a ray first meets the stage or a platform, and that surface's normal
pub unsafe fn ray_hit(boma: *mut BattleObjectModuleAccessor, start: &Vector2f, ray: &Vector2f) -> Option<(Vector2f, Vector2f)> {
    let mut start = WideVector2f::new(start);
    let mut ray = WideVector2f::new(ray);
    let mut pos = WideVector2f([0.0; 4]);
    let mut normal = WideVector2f([0.0; 4]);
    if GroundModule::ray_check_hit_pos_normal(boma, start.as_ptr(), ray.as_ptr(), pos.as_ptr(), normal.as_ptr(), true) & 1 == 0 {
        return None;
    }
    Some((pos.get(), normal.get()))
}

// where a line from one point to another meets the stage, platforms counted or not
pub unsafe fn line_hit(boma: *mut BattleObjectModuleAccessor, from: &Vector2f, to: &Vector2f, platforms: bool) -> Option<Vector2f> {
    let mut from = WideVector2f::new(from);
    let mut to = WideVector2f::new(to);
    let mut offset = WideVector2f([0.0; 4]);
    let mut pos = WideVector2f([0.0; 4]);
    if GroundModule::line_segment_check(boma, from.as_ptr(), to.as_ptr(), offset.as_ptr(), pos.as_ptr(), platforms).is_null() {
        return None;
    }
    Some(pos.get())
}

impl Vec2Ext for Vector2f {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn zero() -> Self {
        Self::new(0.0, 0.0)
    }
}

impl Vec3Ext for Vector3f {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

bitflags! {
    #[derive(Copy, Clone)]
    pub struct Cat1: i32 {
        const AttackN       = 0x1;
        const AttackS3      = 0x2;
        const AttackHi3     = 0x4;
        const AttackLw3     = 0x8;
        const AttackS4      = 0x10;
        const AttackHi4     = 0x20;
        const AttackLw4     = 0x40;
        const AttackAirN    = 0x80;
        const AttackAirF    = 0x100;
        const AttackAirB    = 0x200;
        const AttackAirHi   = 0x400;
        const AttackAirLw   = 0x800;
        const SpecialN      = 0x1000;
        const SpecialS      = 0x2000;
        const SpecialHi     = 0x4000;
        const SpecialLw     = 0x8000;
        const SpecialAny    = 0xF000;
        const Walk          = 0x10000;
        const Dash          = 0x20000;
        const Turn          = 0x40000;
        const TurnDash      = 0x80000;
        const Jump          = 0x100000;
        const JumpButton    = 0x200000;
        const AirEscape     = 0x400000;
        const Squat         = 0x800000;
        const Escape        = 0x1000000;
        const EscapeF       = 0x2000000;
        const EscapeB       = 0x4000000;
        const WallJumpLeft  = 0x8000000;
        const WallJumpRight = 0x10000000;
        const Catch         = 0x20000000;
        const NoCmd         = 0x40000000;
    }

    #[derive(Copy, Clone)]
    pub struct Buttons: i32 {
        const Attack      = 0x1;
        const Special     = 0x2;
        const Jump        = 0x4;
        const Guard       = 0x8;
        const Catch       = 0x10;
        const Smash       = 0x20;
        const JumpMini    = 0x40;
        const CStickOn    = 0x80;
        const StockShare  = 0x100;
        const AttackRaw   = 0x200;
        const AppealHi    = 0x400;
        const SpecialRaw  = 0x800;
        const AppealLw    = 0x1000;
        const AppealSL    = 0x2000;
        const AppealSR    = 0x4000;
        const FlickJump   = 0x8000;
        const GuardHold   = 0x10000;
        const SpecialRaw2 = 0x20000;
        const TiltAttack  = 0x80000;
        const CStickOverride = 0x200000;

        const SpecialAll  = 0x20802;
        const AttackAll   = 0x201;
        const AppealAll   = 0x7400;
    }
}

impl Cat1 {
    pub fn new(boma: *mut BattleObjectModuleAccessor) -> Self {
        unsafe { Cat1::from_bits_retain(ControlModule::get_command_flag_cat(boma, 0)) }
    }
}

pub trait BomaExt {
    unsafe fn is_cat_flag(&mut self, flags: Cat1) -> bool;
    unsafe fn is_button_on(&mut self, buttons: Buttons) -> bool;
    unsafe fn is_button_off(&mut self, buttons: Buttons) -> bool;
    unsafe fn is_button_trigger(&mut self, buttons: Buttons) -> bool;
    unsafe fn was_prev_button_on(&mut self, buttons: Buttons) -> bool;
    unsafe fn stick_x(&mut self) -> f32;
    unsafe fn stick_y(&mut self) -> f32;
    unsafe fn left_stick_x(&mut self) -> f32;
    unsafe fn prev_left_stick_x(&mut self) -> f32;
    unsafe fn left_stick_y(&mut self) -> f32;
    unsafe fn prev_left_stick_y(&mut self) -> f32;
    unsafe fn right_stick_x(&mut self) -> f32;
    unsafe fn prev_right_stick_x(&mut self) -> f32;
    unsafe fn right_stick_y(&mut self) -> f32;
    unsafe fn prev_right_stick_y(&mut self) -> f32;
    unsafe fn is_status(&mut self, kind: i32) -> bool;
    unsafe fn is_status_one_of(&mut self, kinds: &[i32]) -> bool;
    unsafe fn is_prev_status(&mut self, kind: i32) -> bool;
    unsafe fn is_situation(&mut self, kind: i32) -> bool;
    unsafe fn is_prev_situation(&mut self, kind: i32) -> bool;
    unsafe fn is_motion(&mut self, motion: Hash40) -> bool;
    unsafe fn status(&mut self) -> i32;
    unsafe fn lr(&mut self) -> f32;
    unsafe fn get_num_used_jumps(&mut self) -> i32;
    unsafe fn get_jump_count_max(&mut self) -> i32;
    unsafe fn motion_frame(&mut self) -> f32;
    unsafe fn set_rate(&mut self, motion_rate: f32);
    unsafe fn status_frame(&mut self) -> i32;
    unsafe fn change_status_req(&mut self, kind: i32, repeat: bool) -> i32;
    unsafe fn set_status_kind_interrupt(&mut self, kind: i32);
    unsafe fn is_fighter(&mut self) -> bool;
    unsafe fn is_weapon(&mut self) -> bool;
    unsafe fn is_item(&mut self) -> bool;
    unsafe fn kind(&mut self) -> i32;
    unsafe fn get_int(&mut self, what: i32) -> i32;
    unsafe fn inc_int(&mut self, what: i32);
    unsafe fn dec_int(&mut self, what: i32);
    unsafe fn get_float(&mut self, what: i32) -> f32;
    unsafe fn get_int64(&mut self, what: i32) -> u64;
    unsafe fn is_flag(&mut self, what: i32) -> bool;
    unsafe fn set_int(&mut self, value: i32, what: i32);
    unsafe fn set_float(&mut self, value: f32, what: i32);
    unsafe fn set_int64(&mut self, value: i64, what: i32);
    unsafe fn set_flag(&mut self, value: bool, what: i32);
    unsafe fn on_flag(&mut self, what: i32);
    unsafe fn off_flag(&mut self, what: i32);
    unsafe fn get_param_int(&mut self, obj: &str, field: &str) -> i32;
    unsafe fn get_param_float(&mut self, obj: &str, field: &str) -> f32;
    unsafe fn enable_transition_term(&mut self, arg2: i32);
    unsafe fn unable_transition_term(&mut self, arg2: i32);
    unsafe fn get_gravity_energy(&mut self) -> &mut FighterKineticEnergyGravity;
}

impl BomaExt for BattleObjectModuleAccessor {
    unsafe fn is_cat_flag(&mut self, flags: Cat1) -> bool {
        Cat1::new(self).intersects(flags)
    }

    unsafe fn is_button_on(&mut self, buttons: Buttons) -> bool {
        Buttons::from_bits_retain(ControlModule::get_button(self)).intersects(buttons)
    }

    unsafe fn is_button_off(&mut self, buttons: Buttons) -> bool {
        !self.is_button_on(buttons)
    }

    unsafe fn is_button_trigger(&mut self, buttons: Buttons) -> bool {
        Buttons::from_bits_retain(ControlModule::get_trigger(self)).intersects(buttons)
    }

    unsafe fn was_prev_button_on(&mut self, buttons: Buttons) -> bool {
        Buttons::from_bits_retain(ControlModule::get_button_prev(self)).intersects(buttons)
    }

    unsafe fn stick_x(&mut self) -> f32 {
        return ControlModule::get_stick_x(self);
    }

    unsafe fn stick_y(&mut self) -> f32 {
        return ControlModule::get_stick_y(self);
    }

    unsafe fn left_stick_x(&mut self) -> f32 {
        if self.is_button_on(Buttons::CStickOverride) {
            return ControlModule::get_sub_stick_x(self);
        } else {
            return ControlModule::get_stick_x(self);
        }
    }

    unsafe fn prev_left_stick_x(&mut self) -> f32 {
        if self.was_prev_button_on(Buttons::CStickOverride) {
            return ControlModule::get_sub_stick_prev_x(self);
        } else {
            return ControlModule::get_stick_prev_x(self);
        }
    }

    unsafe fn left_stick_y(&mut self) -> f32 {
        if self.is_button_on(Buttons::CStickOverride) {
            return ControlModule::get_sub_stick_y(self);
        } else {
            return ControlModule::get_stick_y(self);
        }
    }

    unsafe fn prev_left_stick_y(&mut self) -> f32 {
        if self.was_prev_button_on(Buttons::CStickOverride) {
            return ControlModule::get_sub_stick_prev_y(self);
        } else {
            return ControlModule::get_stick_prev_y(self);
        }
    }

    unsafe fn right_stick_x(&mut self) -> f32 {
        if self.is_button_on(Buttons::CStickOverride) {
            return ControlModule::get_stick_x(self);
        } else {
            return ControlModule::get_sub_stick_x(self);
        }
    }

    unsafe fn prev_right_stick_x(&mut self) -> f32 {
        if self.was_prev_button_on(Buttons::CStickOverride) {
            return ControlModule::get_stick_prev_x(self);
        } else {
            return ControlModule::get_sub_stick_prev_x(self);
        }
    }

    unsafe fn right_stick_y(&mut self) -> f32 {
        if self.is_button_on(Buttons::CStickOverride) {
            return ControlModule::get_stick_y(self);
        } else {
            return ControlModule::get_sub_stick_y(self);
        }
    }

    unsafe fn prev_right_stick_y(&mut self) -> f32 {
        if self.was_prev_button_on(Buttons::CStickOverride) {
            return ControlModule::get_stick_prev_y(self);
        } else {
            return ControlModule::get_sub_stick_prev_y(self);
        }
    }

    unsafe fn is_status(&mut self, kind: i32) -> bool {
        return StatusModule::status_kind(self) == kind;
    }

    unsafe fn is_status_one_of(&mut self, kinds: &[i32]) -> bool {
        let kind = StatusModule::status_kind(self);
        return kinds.contains(&kind);
    }

    unsafe fn is_prev_status(&mut self, kind: i32) -> bool {
        return StatusModule::prev_status_kind(self, 0) == kind;
    }

    unsafe fn is_situation(&mut self, kind: i32) -> bool {
        return StatusModule::situation_kind(self) == kind;
    }

    unsafe fn is_prev_situation(&mut self, kind: i32) -> bool {
        return StatusModule::prev_situation_kind(self) == kind;
    }

    unsafe fn is_motion(&mut self, kind: Hash40) -> bool {
        return MotionModule::motion_kind(self) == kind.hash;
    }

    unsafe fn set_rate(&mut self, motion_rate: f32) {
        MotionModule::set_rate(self, motion_rate);
    }

    unsafe fn motion_frame(&mut self) -> f32 {
        return MotionModule::frame(self);
    }

    unsafe fn status_frame(&mut self) -> i32 {
        return get_fighter_common_from_accessor(self).global_table[CURRENT_FRAME]
            .get_i32();
    }

    unsafe fn change_status_req(&mut self, kind: i32, repeat: bool) -> i32 {
        return StatusModule::change_status_request_from_script(self, kind, repeat) as i32;
    }

    unsafe fn set_status_kind_interrupt(&mut self, kind: i32) {
        StatusModule::set_status_kind_interrupt(self, kind);
        let status_module = *(self as *const BattleObjectModuleAccessor as *const u64).add(0x8);
        *((status_module + 0x98) as *mut i32) = kind;  // StatusModule::status_kind
        *((status_module + 0x9c) as *mut i32) = kind;  // StatusModule::status_kind_next
        get_fighter_common_from_accessor(self).global_table[STATUS_KIND].assign(&L2CValue::I32(kind));
    }

    unsafe fn is_fighter(&mut self) -> bool {
        return smash::app::utility::get_category(self) == *BATTLE_OBJECT_CATEGORY_FIGHTER;
    }

    unsafe fn is_weapon(&mut self) -> bool {
        return smash::app::utility::get_category(self) == *BATTLE_OBJECT_CATEGORY_WEAPON;
    }

    unsafe fn is_item(&mut self) -> bool {
        return smash::app::utility::get_category(self) == *BATTLE_OBJECT_CATEGORY_ITEM;
    }

    unsafe fn kind(&mut self) -> i32 {
        return smash::app::utility::get_kind(self);
    }

    unsafe fn get_num_used_jumps(&mut self) -> i32 {
        return WorkModule::get_int(self, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
    }

    unsafe fn get_jump_count_max(&mut self) -> i32 {
        return WorkModule::get_int(self, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX);
    }

    unsafe fn get_int(&mut self, what: i32) -> i32 {
        WorkModule::get_int(self, what)
    }

    unsafe fn inc_int(&mut self, what: i32) {
        WorkModule::inc_int(self, what)
    }

    unsafe fn dec_int(&mut self, what: i32) {
        WorkModule::dec_int(self, what)
    }

    unsafe fn get_float(&mut self, what: i32) -> f32 {
        WorkModule::get_float(self, what)
    }

    unsafe fn get_int64(&mut self, what: i32) -> u64 {
        WorkModule::get_int64(self, what)
    }

    unsafe fn is_flag(&mut self, what: i32) -> bool {
        WorkModule::is_flag(self, what)
    }

    unsafe fn set_int(&mut self, value: i32, what: i32) {
        WorkModule::set_int(self, value, what)
    }

    unsafe fn set_float(&mut self, value: f32, what: i32) {
        WorkModule::set_float(self, value, what)
    }

    unsafe fn set_int64(&mut self, value: i64, what: i32) {
        WorkModule::set_int64(self, value as u64, what)
    }

    unsafe fn set_flag(&mut self, value: bool, what: i32) {
        WorkModule::set_flag(self, value, what)
    }

    unsafe fn on_flag(&mut self, what: i32) {
        WorkModule::on_flag(self, what)
    }

    unsafe fn off_flag(&mut self, what: i32) {
        WorkModule::off_flag(self, what)
    }

    unsafe fn get_param_int(&mut self, obj: &str, field: &str) -> i32 {
        WorkModule::get_param_int(self, Hash40::new(obj).hash, Hash40::new(field).hash)
    }

    unsafe fn get_param_float(&mut self, obj: &str, field: &str) -> f32 {
        let obj = obj.into();
        let field = field.into();
        WorkModule::get_param_float(self, Hash40::new(obj).hash, Hash40::new(field).hash)
    }

    unsafe fn enable_transition_term(&mut self, arg2: i32) {
        WorkModule::enable_transition_term(self, arg2)
    }
    unsafe fn unable_transition_term(&mut self, arg2: i32) {
        WorkModule::unable_transition_term(self, arg2)
    }

    unsafe fn get_gravity_energy(&mut self) -> &mut FighterKineticEnergyGravity {
        std::mem::transmute::<u64, &mut app::FighterKineticEnergyGravity>(KineticModule::get_energy(
            self,
            *FIGHTER_KINETIC_ENERGY_ID_GRAVITY,
        ))
    }

    unsafe fn status(&mut self) -> i32 {
        return StatusModule::status_kind(self);
    }

    unsafe fn lr(&mut self) -> f32 {
        return PostureModule::lr(self);
    }
}

pub trait LuaUtil {
    unsafe fn get_speed_x(&mut self, kinetic_id: i32) -> f32;
    unsafe fn get_speed_y(&mut self, kinetic_id: i32) -> f32;
    unsafe fn set_speed(&mut self, speed: Vector2f, kinetic_id: i32);
}

impl LuaUtil for L2CAgentBase {
    unsafe fn get_speed_x(&mut self, kinetic_id: i32) -> f32 {
        self.clear_lua_stack();
        smash_script::lua_args!(self, kinetic_id);
        app::sv_kinetic_energy::get_speed_x(self.lua_state_agent)
    }

    unsafe fn get_speed_y(&mut self, kinetic_id: i32) -> f32 {
        self.clear_lua_stack();
        smash_script::lua_args!(self, kinetic_id);
        app::sv_kinetic_energy::get_speed_y(self.lua_state_agent)
    }

    unsafe fn set_speed(&mut self, speed: Vector2f, kinetic_id: i32) {
        self.clear_lua_stack();
        smash_script::lua_args!(self, kinetic_id, speed.x, speed.y);
        app::sv_kinetic_energy::set_speed(self.lua_state_agent);
    }
}

pub trait GetObjects {
    unsafe fn boma(&mut self) -> &'static mut BattleObjectModuleAccessor {
        Self::get_boma(self)
    }

    unsafe fn object(&mut self) -> &'static mut BattleObject {
        Self::get_object(self)
    }

    unsafe fn get_boma(this: &mut Self) -> &'static mut BattleObjectModuleAccessor;
    unsafe fn get_object(this: &mut Self) -> &'static mut BattleObject;
}

impl GetObjects for smash::lib::L2CAgent {
    unsafe fn get_boma(this: &mut Self) -> &'static mut BattleObjectModuleAccessor {
        std::mem::transmute(this.module_accessor)
    }

    unsafe fn get_object(this: &mut Self) -> &'static mut BattleObject {
        std::mem::transmute(this.battle_object)
    }
}

impl GetObjects for BattleObject {
    unsafe fn get_boma(this: &mut Self) -> &'static mut BattleObjectModuleAccessor {
        std::mem::transmute(this.module_accessor)
    }

    unsafe fn get_object(_: &mut Self) -> &'static mut BattleObject {
        panic!("Gannot call GetObjects::get_object on BattleObject!")
    }
}

impl GetObjects for BattleObjectModuleAccessor {
    unsafe fn get_boma(_: &mut Self) -> &'static mut BattleObjectModuleAccessor {
        panic!("Gannot call GetObjects::get_boma on BattleObjectModuleAccessor!")
    }

    unsafe fn get_object(this: &mut Self) -> &'static mut BattleObject {
        std::mem::transmute(get_battle_object_from_id(
            this.battle_object_id,
        ))
    }
}
