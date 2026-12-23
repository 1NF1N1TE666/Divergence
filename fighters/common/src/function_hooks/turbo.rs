// claude code: turbo. holding attack or special mashes it, only for the move that's out. a script that asks "was this button
// just pressed?" is told yes every few frames (Luigi's Cyclone, Mach Tornado), and nothing else hears of it: no command, no
// buffer, so a held button never starts a move. if the script wants to change status over it (a charge's release), the change
// is refused, and that status gets no more of them. nothing repeats while the C-stick is used, since it presses attack or
// special of its own
use super::*;

// a held button is pressed again every this many frames
const REPEAT_FRAME: i32 = 3;

// true for the buttons that repeat
fn is_repeat_button(button: i32) -> bool {
    [
        *CONTROL_PAD_BUTTON_ATTACK,
        *CONTROL_PAD_BUTTON_ATTACK_RAW,
        *CONTROL_PAD_BUTTON_SPECIAL,
        *CONTROL_PAD_BUTTON_SPECIAL_RAW,
        *CONTROL_PAD_BUTTON_SPECIAL_RAW2
    ].contains(&button)
}

// true for the fighters whose moves store a press and change status by it later (Dancing Blade, Cross Slash, Flip Jump...),
// which is_repeat_request can't see coming. none of them has a move to mash
unsafe fn stores_presses(boma: &mut BattleObjectModuleAccessor) -> bool {
    [
        *FIGHTER_KIND_MARTH,
        *FIGHTER_KIND_LUCINA,
        *FIGHTER_KIND_ROY,
        *FIGHTER_KIND_CHROM,
        *FIGHTER_KIND_CLOUD,
        *FIGHTER_KIND_SHULK,
        *FIGHTER_KIND_DEMON,
        *FIGHTER_KIND_KOOPAJR,
        *FIGHTER_KIND_LITTLEMAC,
        *FIGHTER_KIND_MIIFIGHTER,
        *FIGHTER_KIND_PALUTENA,
        *FIGHTER_KIND_SZEROSUIT,
        *FIGHTER_KIND_ZELDA,
        *FIGHTER_KIND_PIKMIN,
        *FIGHTER_KIND_BUDDY,
        *FIGHTER_KIND_INKLING
    ].contains(&boma.kind())
}

// a fighter's inputs for this frame (main 0x6b92c0, FighterControlModuleImpl's update), before any of its scripts run: counts
// how long attack or special has been held, and whether that's a repeat
#[skyline::hook(offset = 0x6b92c0)]
unsafe fn update_control(module: *const *mut BattleObjectModuleAccessor, arg: u64) {
    original!()(module, arg);
    let boma = &mut **module.add(1);
    let object = boma.object();
    if !VarModule::has_var_module(object) {
        return;
    }
    let buttons = Buttons::AttackAll | Buttons::SpecialAll;
    let is_held = boma.is_button_on(buttons) && !boma.is_button_trigger(buttons) && !boma.is_button_on(Buttons::CStickOn);
    let frame = if is_held { VarModule::get_int(object, vars::common::instance::HOLD_FRAME) + 1 } else { 0 };
    VarModule::set_int(object, vars::common::instance::HOLD_FRAME, frame);
    VarModule::set_flag(object, vars::common::instance::HOLD_REPEAT, is_held && frame % REPEAT_FRAME == 0);
    VarModule::off_flag(object, vars::common::instance::HOLD_REPEAT_READ);
}

// a script asking whether a button was just pressed
#[skyline::hook(replace = ControlModule::check_button_trigger)]
unsafe fn check_button_trigger_hook(boma: &mut BattleObjectModuleAccessor, button: i32) -> bool {
    if original!()(boma, button) {
        return true;
    }
    if !is_repeat_button(button) || !boma.is_fighter() {
        return false;
    }
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::HOLD_REPEAT)
    || VarModule::is_flag(object, vars::common::status::HOLD_REPEAT_OFF)
    || !ControlModule::check_button_on(boma, button)
    || boma.is_status(*FIGHTER_STATUS_KIND_JUMP_SQUAT)
    || stores_presses(boma) {
        return false;
    }
    VarModule::on_flag(object, vars::common::instance::HOLD_REPEAT_READ);
    true
}

// true when a script asks to change status on a frame it was told of a repeat (lua_bind_hook.rs), which also ends the repeats
// for this status. a move ending into standing, falling or landing isn't the button's doing, so it goes through
pub unsafe fn is_repeat_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> bool {
    let object = boma.object();
    if !VarModule::is_flag(object, vars::common::instance::HOLD_REPEAT_READ)
    || [
        *FIGHTER_STATUS_KIND_WAIT,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT,
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL,
        *FIGHTER_STATUS_KIND_FALL_SPECIAL,
        *FIGHTER_STATUS_KIND_LANDING,
        *FIGHTER_STATUS_KIND_LANDING_LIGHT,
        *FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
    ].contains(&status_kind) {
        return false;
    }
    VarModule::on_flag(object, vars::common::status::HOLD_REPEAT_OFF);
    true
}

// R.O.B.'s Arm Rotor counts a held button as a press once it's been let go, which a held one never is
pub unsafe extern "C" fn arm_rotor_turbo(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if boma.kind() == *FIGHTER_KIND_ROBOT
    && boma.is_status(*FIGHTER_ROBOT_STATUS_KIND_SPECIAL_S_ATTACK)
    && VarModule::is_flag(fighter.battle_object, vars::common::instance::HOLD_REPEAT) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_ARMSPIN_FLAG_PUSH_B_RELEASE);
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(update_control, check_button_trigger_hook);
}
