use super::*;

// hdr: HDR's hitstun physics (fighters/common/src/function_hooks/energy/damage.rs): hitstun uses the
// fighter's own gravity and fall speed (fixed ones on inescapable hits), plus the patches in install(). the gravity reads are changed
#[skyline::hook(offset = 0x6d2498, inline)]
unsafe fn hitstun_gravity_1(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[19].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_accel_y = crate::fighters::common::general_statuses::damage::hitstun_gravity(boma);
    ctx.registers_f[0].set_s(air_accel_y)
}

// hitstun fall speed, first read: the fighter's own air_speed_y_stable
#[skyline::hook(offset = 0x6d24c0, inline)]
unsafe fn hitstun_fall_speed_1(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[19].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_speed_y_stable = crate::fighters::common::general_statuses::damage::hitstun_fall_speed(boma);
    ctx.registers_f[0].set_s(air_speed_y_stable)
}

// hitstun gravity, second read
#[skyline::hook(offset = 0x6c399c, inline)]
unsafe fn hitstun_gravity_2(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[23].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_accel_y = crate::fighters::common::general_statuses::damage::hitstun_gravity(boma);
    ctx.registers_f[0].set_s(air_accel_y);
}

// hitstun fall speed, second read
#[skyline::hook(offset = 0x6c39c4, inline)]
unsafe fn hitstun_fall_speed_2(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[23].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_speed_y_stable = crate::fighters::common::general_statuses::damage::hitstun_fall_speed(boma);
    ctx.registers_f[0].set_s(air_speed_y_stable);
}

// hitstun gravity, third read
#[skyline::hook(offset = 0x6d5920, inline)]
unsafe fn hitstun_gravity_3(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[20].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_accel_y = crate::fighters::common::general_statuses::damage::hitstun_gravity(boma);
    ctx.registers_f[0].set_s(air_accel_y)
}

// hitstun fall speed, third read
#[skyline::hook(offset = 0x6d5948, inline)]
unsafe fn hitstun_fall_speed_3(ctx: &mut skyline::hooks::InlineCtx) {
    let work_module = ctx.registers[20].x();
    let boma = *(work_module as *mut *mut BattleObjectModuleAccessor).add(1);
    let air_speed_y_stable = crate::fighters::common::general_statuses::damage::hitstun_fall_speed(boma);
    ctx.registers_f[0].set_s(air_speed_y_stable)
}

// claude code: Melee's knockback stacking, without its 10 frame lockout. the game runs this on every hit against an
// airborne fighter, before the launch is stored. on each axis, the old and new launch speeds add if they oppose, else
// the stronger one stays. hitstun and DI are the new hit's. vanilla's own stacking, inside the original, is turned off
// by `damage_speed_composition_speed` (common.prcxml). inescapable hits never stack (general_statuses/damage.rs)
#[skyline::hook(offset = 0x6c5ab0)]
unsafe fn stack_knockback(module: u64, boma: &mut BattleObjectModuleAccessor, hit: *const u8, arg4: i32, launch: &mut [f32; 4], arg6: i32, is_stacked: *mut bool) -> bool {
    let ret = original!()(module, boma, hit, arg4, launch, arg6, is_stacked);
    // the angle is checked too, for attackers that can't be marked (items)
    let angle = *(hit.add(0x88) as *const i32);
    let is_no_stack = angle >= 362 || VarModule::is_flag(boma.object(), vars::common::instance::NO_KNOCKBACK_STACK);
    // the launch is switched off during electric hitlag, but still there. switched off anywhere else, it's over
    let is_launched = KineticModule::is_enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE)
        || boma.is_status_one_of(&crate::fighters::common::general_statuses::damage::hit_statuses());
    if is_no_stack || !is_launched {
        return ret;
    }
    let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE) as *mut smash::app::KineticEnergy;
    let old = [lua_bind::KineticEnergy::get_speed_x(energy), lua_bind::KineticEnergy::get_speed_y(energy)];
    for axis in 0..2 {
        if old[axis] * launch[axis] < 0.0 {
            launch[axis] += old[axis];
        } else if old[axis].abs() > launch[axis].abs() {
            launch[axis] = old[axis];
        }
    }
    ret
}

// installs this file's hooks
pub fn install() {
    unsafe {
        skyline::patching::Patch::in_text(0x6d2498).nop();
        skyline::patching::Patch::in_text(0x6d24c0).nop();
        skyline::patching::Patch::in_text(0x6c399c).nop();
        skyline::patching::Patch::in_text(0x6c39c4).nop();
        skyline::patching::Patch::in_text(0x6d5920).nop();
        skyline::patching::Patch::in_text(0x6d5948).nop();
        skyline::patching::Patch::in_text(0x6d1f20).nop();
        skyline::patching::Patch::in_text(0x6d1f24).nop();
        skyline::patching::Patch::in_text(0x6d1f48).nop();
        skyline::patching::Patch::in_text(0x6d1f4c).nop();
        skyline::patching::Patch::in_text(0x6cf574).data(0x320003F8);
        skyline::patching::Patch::in_text(0x6d1624).data(0x320003F8);
        skyline::patching::Patch::in_text(0x6c3568).data(0x320003E8);
        skyline::patching::Patch::in_text(0x6c3764).data(0x320003E8);
    }
    skyline::install_hooks!(
        hitstun_gravity_1,
        hitstun_fall_speed_1,
        hitstun_gravity_2,
        hitstun_fall_speed_2,
        hitstun_gravity_3,
        hitstun_fall_speed_3,
        stack_knockback
    );
}
