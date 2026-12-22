// claude code: turbo. every held button is a fresh press every few frames, for every fighter and moveset. the sticks are not
// buttons: nothing repeats while the C-stick is used, since it presses buttons of its own, and tap jump never does
use super::*;

// a held button is pressed again every this many frames, one more than the input buffer (common `precede`), so that each
// press is out of the buffer before the next
const TURBO_FRAME: u8 = 4;

// buttons that never repeat. FlickJump is the left stick's tap jump
const NO_TURBO: Buttons = Buttons::FlickJump;

// the button behind each of the game's press counters, in its own order (table at 0x4539fec)
const COUNTED_BUTTONS: [Buttons; 18] = [
    Buttons::Attack,
    Buttons::Special,
    Buttons::Jump,
    Buttons::Guard,
    Buttons::Smash,
    Buttons::AppealHi,
    Buttons::AppealLw,
    Buttons::AppealSL,
    Buttons::AppealSR,
    Buttons::Catch,
    Buttons::JumpMini,
    Buttons::CStickOn,
    Buttons::FlickJump,
    Buttons::StockShare,
    Buttons::AttackRaw,
    Buttons::SpecialRaw,
    Buttons::GuardHold,
    Buttons::SpecialRaw2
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
    for (button, count) in COUNTED_BUTTONS.iter().zip(state.press_count.iter()) {
        if count.last >= TURBO_FRAME - 1 {
            turbo |= button.bits();
        }
    }
    turbo & state.button & !NO_TURBO.bits()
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
