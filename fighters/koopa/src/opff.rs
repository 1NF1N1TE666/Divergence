// Bowser's per-frame code: fixes for the Dash Slash and Flying Fortress customs.

use super::*;
use globals::*;
use config::Special;

// claude code: Dash Slash (side B custom 3). Sm4sh's aerial Dash Slash lands into a plain landing (its
// pseudo-wavedash). Ultimate's SPECIAL_S instead swaps to the grounded motion on landing. Landing at any frame
// of the move goes to LANDING_LIGHT, which keeps the forward speed.
// Set while an airborne Dash Slash is in SPECIAL_S, per entry id. SPECIAL_S main_loop swaps the situation itself,
// so is_situation_changed misses the landing. Landing is read as "was air, now ground".
static mut DASH_SLASH_AIR: [bool; 8] = [false; 8];

// ends an airborne Dash Slash in a light landing
unsafe extern "C" fn dash_slash_landing(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8;
    if config::custom_number(boma, Special::Side) != 3
    || StatusModule::status_kind(boma) != *FIGHTER_STATUS_KIND_SPECIAL_S {
        DASH_SLASH_AIR[entry] = false;
        return;
    }
    let grounded = StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND
        || GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_DOWN as u32);
    if !grounded {
        DASH_SLASH_AIR[entry] = true;
        return;
    }
    if DASH_SLASH_AIR[entry] {
        DASH_SLASH_AIR[entry] = false;
        AttackModule::clear_all(boma);
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_GROUND), true);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING_LIGHT.into(), false.into());
    }
}

// claude code: Flying Fortress (up B custom 2) from the ground. Sm4sh's ground script goes airborne at F6
// (situation air + correct air + speed 0/3.9). Ultimate's SpecialHiA main_loop lands into LANDING_FALL_SPECIAL
// on any status frame >= 1 that still reads GROUND, and its init rebuilds gravity from the summed y speed, which
// is 0 on the floor: the ACMD-only launch landed at once. Here the grounded status at anim F5 is lifted 1 unit
// (no floor touch next frame), set to air, and swapped to SPECIAL_HI_A, whose inherited motion frame stays
// under the air script's F7 launch box (a later swap skipped it); A's first 2 frames after a swap from SPECIAL_HI_G
// (never an air start) get gravity speed 3.9 if init zeroed it.
unsafe extern "C" fn flying_fortress_ground(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if config::custom_number(boma, Special::Up) != 2 {
        return;
    }
    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_A {
        if (*boma).status_frame() <= 1
        && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_G
        && KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) < 1.0
        && MotionModule::frame(boma) < 10.0 {
            GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 3.9);
        }
        return;
    }
    if MotionModule::motion_kind(boma) != hash40("special_hi")
    || StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND
    || MotionModule::frame(boma) < 5.0 {
        return;
    }
    PostureModule::add_pos(boma, &Vector3f { x: 0.0, y: 1.0, z: 0.0 });
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), true);
    fighter.change_status(FIGHTER_KOOPA_STATUS_KIND_SPECIAL_HI_A.into(), false.into());
}

// installs this file's hooks
pub fn install(agent: &mut Agent) {
    agent.on_line(Main, dash_slash_landing);
    agent.on_line(Main, flying_fortress_ground);
}
