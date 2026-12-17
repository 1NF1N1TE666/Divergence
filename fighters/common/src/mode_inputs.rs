// claude code: the inputs that open modes, shared by every mode that has one. each frame it reads every such
// mode's input (src/mode_input.rs, set in config.toml), opens the most specific one that matches, and keeps the
// buttons' own moves from coming out while that mode is open. one mode is open at a time.
// a new mode: an Option<ModeInput> in config.rs's Modes, a line in InputMode, MODES and input_of here, then in
// its own frame function is_open to start, is_held while its buttons are all down, and close when it's done
use super::*;
use crate::mode_input::{self, ModeInput};
use vars::common::instance::{INPUT_B_SPENT, INPUT_HELD, INPUT_HISTORY, INPUT_HISTORY_NEXT, INPUT_LEFT, INPUT_OPEN};

// the modes with an input. the number is what INPUT_OPEN holds while that one is open
#[derive(Clone, Copy, PartialEq)]
pub enum InputMode {
    MonadoArts = 1
}

const MODES: [InputMode; 1] = [InputMode::MonadoArts];

// a motion's buttons may come this many frames before the stick gets there
const EARLY_BUTTON_FRAME: i32 = 3;
// a move one of the buttons started this recently is taken back when the input opens a mode
const UNDO_MOVE_FRAME: i32 = 3;

// this mode's input for this fighter, None when they can't use it now
unsafe fn input_of(boma: &mut BattleObjectModuleAccessor, mode: InputMode) -> Option<ModeInput> {
    match mode {
        InputMode::MonadoArts => modes::monado_input(boma)
    }
}

// true when this fighter can open any mode now
unsafe fn has_input(boma: &mut BattleObjectModuleAccessor) -> bool {
    MODES.iter().any(|mode| input_of(boma, *mode).is_some())
}

// true while this mode is the open one
pub unsafe fn is_open(boma: &mut BattleObjectModuleAccessor, mode: InputMode) -> bool {
    VarModule::get_int(boma.object(), INPUT_OPEN) == mode as i32
}

// true while every button of this mode's input is down: letting go of any one ends it
pub unsafe fn is_held(boma: &mut BattleObjectModuleAccessor, mode: InputMode) -> bool {
    input_of(boma, mode).map_or(false, |input| is_all_down(boma, input))
}

// closes the open mode and gives the moves back
pub unsafe fn close(boma: &mut BattleObjectModuleAccessor) {
    if VarModule::get_int(boma.object(), INPUT_OPEN) != 0 {
        VarModule::set_int(boma.object(), INPUT_OPEN, 0);
        lock_moves(boma, false);
        hold_back_left(boma);
    }
}

// one of the input's buttons, down or not. the raw bits are the buttons themselves: the C-stick never sets them,
// and the attack + special smash shortcut, which clears the plain ones, leaves them. jump is never the stick.
// the default input reads the plain special bit
unsafe fn is_down(boma: &mut BattleObjectModuleAccessor, input: ModeInput, button: u8) -> bool {
    boma.is_button_on(match button {
        mode_input::GUARD => Buttons::Guard,
        mode_input::JUMP => Buttons::Jump,
        mode_input::ATTACK => Buttons::AttackRaw,
        _ if input == ModeInput::DEFAULT => Buttons::Special,
        _ => Buttons::SpecialRaw
    })
}

// true when every button of the input is down
unsafe fn is_all_down(boma: &mut BattleObjectModuleAccessor, input: ModeInput) -> bool {
    mode_input::BUTTONS.iter().all(|button| !input.has(*button) || is_down(boma, input, *button))
}

// after a mode closes, its buttons that are still down do nothing until they're let go: their own commands are
// dropped each frame. a held guard still shields, and can't air dodge
unsafe fn hold_back_left(boma: &mut BattleObjectModuleAccessor) {
    let object: *mut BattleObject = boma.object();
    let mut left = VarModule::get_int(object, INPUT_LEFT) as u8;
    if left == 0 {
        return;
    }
    for button in mode_input::BUTTONS.iter().copied() {
        let (buttons, commands): (Buttons, &[i32]) = match button {
            mode_input::GUARD => (Buttons::Guard, &[*FIGHTER_PAD_CMD_CAT1_AIR_ESCAPE]),
            mode_input::JUMP => (Buttons::Jump, &[*FIGHTER_PAD_CMD_CAT1_JUMP, *FIGHTER_PAD_CMD_CAT1_JUMP_BUTTON]),
            mode_input::ATTACK => (Buttons::AttackRaw, &[
                *FIGHTER_PAD_CMD_CAT1_ATTACK_N,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_S3,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_HI3,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_LW3,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_S4,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_HI4,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_LW4,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_AIR_N,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_AIR_F,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_AIR_B,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_AIR_HI,
                *FIGHTER_PAD_CMD_CAT1_ATTACK_AIR_LW,
                *FIGHTER_PAD_CMD_CAT1_CATCH
            ]),
            _ => (Buttons::Special | Buttons::SpecialRaw, &[
                *FIGHTER_PAD_CMD_CAT1_SPECIAL_N,
                *FIGHTER_PAD_CMD_CAT1_SPECIAL_S,
                *FIGHTER_PAD_CMD_CAT1_SPECIAL_HI,
                *FIGHTER_PAD_CMD_CAT1_SPECIAL_LW
            ])
        };
        if left & button == 0 {
            continue;
        }
        if !boma.is_button_on(buttons) {
            left &= !button;
            continue;
        }
        // an attack off the C-stick isn't the held button's
        if button == mode_input::ATTACK && boma.is_button_on(Buttons::CStickOn) {
            continue;
        }
        for command in commands {
            ControlModule::clear_command_one(boma, *FIGHTER_PAD_COMMAND_CATEGORY1, *command);
        }
    }
    VarModule::set_int(object, INPUT_LEFT, left as i32);
}

// the stick's entry `age` frames ago, 0 past what's kept
unsafe fn past_stick(object: *mut BattleObject, age: usize) -> i32 {
    if age >= mode_input::HISTORY {
        return 0;
    }
    let next = VarModule::get_int(object, INPUT_HISTORY_NEXT) as usize;
    VarModule::get_int(object, INPUT_HISTORY + ((next + mode_input::HISTORY - 1 - age) % mode_input::HISTORY) as i32)
}

// adds this frame's stick. in hitstop only a new direction counts, so the motion waits it out
unsafe fn keep_stick(boma: &mut BattleObjectModuleAccessor) {
    let object: *mut BattleObject = boma.object();
    let last = past_stick(object, 0);
    // the C-stick takes over the left stick's values while it's used
    let direction = if boma.is_button_on(Buttons::CStickOn) && last != 0 {
        last.abs()
    } else {
        mode_input::stick_direction(boma.stick_x(), boma.stick_y())
    };
    if StopModule::is_stop(boma) && direction == last.abs() {
        return;
    }
    let next = VarModule::get_int(object, INPUT_HISTORY_NEXT);
    VarModule::set_int(object, INPUT_HISTORY + next, mode_input::stick_entry(direction, PostureModule::lr(boma) > 0.0, last));
    VarModule::set_int(object, INPUT_HISTORY_NEXT, (next + 1) % mode_input::HISTORY as i32);
}

// forgets the stick's history, so a motion opens one thing only
unsafe fn forget_stick(boma: &mut BattleObjectModuleAccessor) {
    for index in 0..mode_input::HISTORY as i32 {
        VarModule::set_int(boma.object(), INPUT_HISTORY + index, 0);
    }
}

// true when this mode's input opens it this frame. without a motion, its buttons all down are enough, in any
// order. with one, the last of them has to go down as the motion ends or right after
unsafe fn is_input_in(boma: &mut BattleObjectModuleAccessor, mode: InputMode, input: ModeInput) -> bool {
    let object: *mut BattleObject = boma.object();
    let held_id = INPUT_HELD + mode as i32;
    if !is_all_down(boma, input) {
        VarModule::set_int(object, held_id, 0);
        return false;
    }
    let held = VarModule::get_int(object, held_id);
    if held == 0 || !StopModule::is_stop(boma) {
        VarModule::set_int(object, held_id, held + 1);
    }
    // all of them left over from the last mode: one has to be let go and pressed again
    if VarModule::get_int(object, INPUT_LEFT) as u8 & input.buttons == input.buttons {
        return false;
    }
    if input.has_motion() {
        return held <= EARLY_BUTTON_FRAME && input.motion_done(&|age| past_stick(object, age));
    }
    if !input.has(mode_input::SPECIAL) {
        return true;
    }
    // a B press that went to an up-B is spent: holding B on through the up-B and adding the rest opens nothing
    if boma.is_cat_flag(Cat1::SpecialHi) {
        VarModule::on_flag(object, INPUT_B_SPENT);
    }
    !VarModule::is_flag(object, INPUT_B_SPENT)
}

// takes back a move one of the buttons started just before the others came. air specials, air dodges and
// double jumps go on: those are used up once they start
unsafe fn undo_move(boma: &mut BattleObjectModuleAccessor, input: ModeInput) {
    if boma.status_frame() > UNDO_MOVE_FRAME || StopModule::is_stop(boma) {
        return;
    }
    let is_ground = boma.is_situation(*SITUATION_KIND_GROUND);
    let is_attack = input.has(mode_input::ATTACK) && boma.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_ATTACK,
        *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3,
        *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4_START,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_START,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_START,
        *FIGHTER_STATUS_KIND_ATTACK_AIR,
        *FIGHTER_STATUS_KIND_CATCH,
        *FIGHTER_STATUS_KIND_CATCH_DASH,
        *FIGHTER_STATUS_KIND_CATCH_TURN
    ]);
    let is_jump = input.has(mode_input::JUMP) && boma.is_status(*FIGHTER_STATUS_KIND_JUMP_SQUAT);
    let is_special = input.has(mode_input::SPECIAL) && is_ground && boma.is_status_one_of(&[
        *FIGHTER_STATUS_KIND_SPECIAL_N,
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW
    ]);
    if is_attack || is_jump || is_special {
        boma.change_status_req(if is_ground { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL }, false);
    }
}

// the air statuses lock_moves covers
unsafe fn lock_air_statuses() -> [i32; 4] {
    [*FIGHTER_STATUS_KIND_JUMP, *FIGHTER_STATUS_KIND_JUMP_AERIAL, *FIGHTER_STATUS_KIND_FALL, *FIGHTER_STATUS_KIND_FALL_AERIAL]
}

// while a mode is open in shield, they can't roll, dodge, jump or up-B out, so the stick only points its menu.
// only touched in shield: a status the fighter leaves shield for sets its own transitions
// in the air (jump or fall) the same goes for air dodge, specials and the double jump
unsafe fn lock_moves(boma: &mut BattleObjectModuleAccessor, lock: bool) {
    let groups = if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD]) {
        [*FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ESCAPE, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_JUMP, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_SPECIAL]
    } else if boma.is_status_one_of(&lock_air_statuses()) {
        [*FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ESCAPE, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL]
    } else {
        return;
    };
    for group in groups {
        if lock {
            WorkModule::unable_transition_term_group(boma, group);
        } else {
            WorkModule::enable_transition_term_group(boma, group);
        }
    }
}

// keeps the moves in while a mode is open. the lock is enough for guard + special; any other input also drops
// every buffered command (attacks, jumps, grabs, dashes, Ryu's motions) each frame. walking is left alone
unsafe fn block_moves(boma: &mut BattleObjectModuleAccessor, input: ModeInput) {
    lock_moves(boma, true);
    if input != ModeInput::DEFAULT {
        ControlModule::clear_command(boma, true);
        ControlModule::reset_special_command(boma, true);
    }
}

// every frame, every fighter, before the modes themselves (opff.rs): reads the inputs and opens the winner
pub unsafe extern "C" fn mode_input_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if !has_input(boma) {
        return;
    }
    if boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY]) {
        reset(boma);
        return;
    }
    let object: *mut BattleObject = boma.object();
    for mode in MODES.iter().copied() {
        if is_open(boma, mode) {
            if let Some(input) = input_of(boma, mode) {
                block_moves(boma, input);
            }
            return;
        }
    }
    if function_hooks::is_cpu(boma) {
        return;
    }
    hold_back_left(boma);
    keep_stick(boma);
    if !boma.is_button_on(Buttons::Special | Buttons::SpecialRaw) {
        VarModule::off_flag(object, INPUT_B_SPENT);
    }
    // every input is read every frame, so each one's held frames stay right
    let mut winner: Option<(InputMode, ModeInput)> = None;
    for mode in MODES.iter().copied() {
        let Some(input) = input_of(boma, mode) else { continue };
        if is_input_in(boma, mode, input) && winner.map_or(true, |(_, best)| input.rank() > best.rank()) {
            winner = Some((mode, input));
        }
    }
    let Some((mode, input)) = winner else { return };
    VarModule::set_int(object, INPUT_OPEN, mode as i32);
    VarModule::set_int(object, INPUT_LEFT, input.buttons as i32);
    forget_stick(boma);
    // the buffered presses go, so no air dodge, special or attack comes after
    ControlModule::clear_command(boma, true);
    if input != ModeInput::DEFAULT {
        undo_move(boma, input);
    }
    block_moves(boma, input);
}

// nothing open, nothing remembered but the buttons still down (INPUT_LEFT), so a KO can't reopen a mode by itself
unsafe fn reset(boma: &mut BattleObjectModuleAccessor) {
    close(boma);
    forget_stick(boma);
    VarModule::off_flag(boma.object(), INPUT_B_SPENT);
    for mode in MODES.iter().copied() {
        VarModule::set_int(boma.object(), INPUT_HELD + mode as i32, 0);
    }
}

// a fighter starting a match, or a training-mode reset
unsafe extern "C" fn mode_input_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    if has_input(boma) {
        reset(boma);
        VarModule::set_int(boma.object(), INPUT_LEFT, 0);
    }
}

// installs the resets
pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(mode_input_start)
        .on_init(mode_input_start)
        .install();
}
