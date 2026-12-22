// claude code: turbo. a held attack or special button is a fresh press every few frames, for every fighter and moveset. every
// other button is vanilla, and nothing repeats while the C-stick is used, since it presses attack or special of its own
use super::*;

// a held button is pressed again every this many frames. as long as the input buffer (common `precede`), so a held button is
// always buffered
const TURBO_FRAME: u8 = 3;

// the buttons that repeat, each with its place in the game's press counters (table at 0x4539fec)
const TURBO_BUTTONS: [(usize, Buttons); 5] = [
    (0, Buttons::Attack),
    (1, Buttons::Special),
    (14, Buttons::AttackRaw),
    (15, Buttons::SpecialRaw),
    (17, Buttons::SpecialRaw2)
];

// frames since a button's last two presses, up to 0xFE
#[repr(C)]
struct PressCount {
    before_last: u8,
    last: u8
}

// the inputs ControlModule keeps, at 0x20 in it. raw bits, since the game has some that Buttons doesn't name
#[repr(C)]
struct InputState {
    sticks: [u8; 0x7C],
    button: i32,
    button_prev: i32,
    button_kept: i32,
    trigger: i32,
    release: i32,
    press_count: [PressCount; 18]
}

// the held buttons due for another press
fn turbo_buttons(state: &InputState) -> i32 {
    if state.button & Buttons::CStickOn.bits() != 0 {
        return 0;
    }
    let mut turbo = 0;
    for (index, button) in TURBO_BUTTONS {
        if state.press_count[index].last >= TURBO_FRAME - 1 {
            turbo |= button.bits();
        }
    }
    turbo & state.button
}

// reads this frame's inputs. a button the last frame didn't have is a press, so the ones due for another are taken out of the
// last frame first: the game makes the press itself, and its commands, buffer and counters follow. the button stays held
#[skyline::hook(offset = 0x3f9140)]
unsafe fn update_input_state(state: &mut InputState, controller: u64) {
    let turbo = turbo_buttons(state);
    state.button &= !turbo;
    original!()(state, controller);
    // let go on this very frame: still a release
    let let_go = turbo & !state.button;
    state.button_prev |= let_go;
    state.release |= let_go;
}

// R.O.B.'s Arm Rotor only counts a press after the button was let go, which a held one never is
pub unsafe extern "C" fn arm_rotor_turbo(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if boma.kind() == *FIGHTER_KIND_ROBOT
    && boma.is_status(*FIGHTER_ROBOT_STATUS_KIND_SPECIAL_S_ATTACK)
    && boma.is_button_trigger(Buttons::Special) {
        WorkModule::on_flag(boma, *FIGHTER_ROBOT_STATUS_ARMSPIN_FLAG_PUSH_B_RELEASE);
    }
}

// installs this file's hooks
pub fn install() {
    skyline::install_hooks!(update_input_state);
}
