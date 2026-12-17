// claude code: the input that opens a mode: how config.toml writes it, and how its motion is found in the
// stick's recent directions. no game calls in here, so it can be tested on a PC; the fighter side (buttons,
// stick, who opens) is fighters/common/src/mode_inputs.rs. the step rules (skippable diagonals, a time limit
// per step, facing from the first step) follow Dionysus's command reader

// the four buttons, as bits of ModeInput::buttons
pub const GUARD: u8 = 1;
pub const JUMP: u8 = 2;
pub const ATTACK: u8 = 4;
pub const SPECIAL: u8 = 8;
pub const BUTTONS: [u8; 4] = [GUARD, JUMP, ATTACK, SPECIAL];

// every motion, in numpad digits (6 = forward), with its steps. 5 is the stick let go between two taps.
// later ones win a tie, so the shoryus come after the quarter circles
const MOTIONS: [(&str, &[u8]); 13] = [
    ("22", &[2, 5, 2]),
    ("44", &[4, 5, 4]),
    ("66", &[6, 5, 6]),
    ("214", &[2, 1, 4]),
    ("236", &[2, 3, 6]),
    ("421", &[4, 2, 1]),
    ("623", &[6, 2, 3]),
    ("63214", &[6, 3, 2, 1, 4]),
    ("41236", &[4, 1, 2, 3, 6]),
    ("214214", &[2, 1, 4, 2, 1, 4]),
    ("236236", &[2, 3, 6, 2, 3, 6]),
    ("632146", &[6, 3, 2, 1, 4, 6]),
    ("412364", &[4, 1, 2, 3, 6, 4]),
];

// frames the stick may take to get from one step to the next
const STEP_LIFE: usize = 10;
// frames a finished motion waits for its buttons
const MOTION_LIFE: usize = 8;
// frames the stick may rest in the middle between two steps, for a half circle's flick back
const NEUTRAL_LIFE: usize = 3;
// how far the stick has to lean to count as a direction
const STICK_DEAD_ZONE: f32 = 0.4;

// frames of stick to keep: enough for the longest motion at its slowest
pub const HISTORY: usize = 96;

// what opens a mode: an optional motion, then buttons held together
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModeInput {
    // its place in MOTIONS
    motion: Option<usize>,
    pub buttons: u8,
}

impl ModeInput {
    // guard + special, a mode's input when config.toml doesn't give one
    pub const DEFAULT: ModeInput = ModeInput { motion: None, buttons: GUARD | SPECIAL };

    // "236_attack_special" -> the input. None if it doesn't read right
    pub fn parse(text: &str) -> Option<ModeInput> {
        let mut parts: Vec<&str> = text.split('_').collect();
        let motion = MOTIONS.iter().position(|(name, _)| *name == parts[0]);
        if motion.is_some() {
            parts.remove(0);
        }
        let mut input = ModeInput { motion, buttons: 0 };
        for part in parts {
            let button = match part {
                "guard" => GUARD,
                "jump" => JUMP,
                "attack" => ATTACK,
                "special" => SPECIAL,
                _ => return None
            };
            if input.has(button) {
                return None;
            }
            input.buttons |= button;
        }
        if input.buttons == 0 { None } else { Some(input) }
    }

    // true when the input uses this button
    pub fn has(&self, button: u8) -> bool {
        self.buttons & button != 0
    }

    // true when the input starts with a motion
    pub fn has_motion(&self) -> bool {
        self.motion.is_some()
    }

    // how specific the input is, for two that match at once: the longer motion, then more buttons
    pub fn rank(&self) -> (usize, u32, Option<usize>) {
        (self.motion.map_or(0, |motion| MOTIONS[motion].0.len()), self.buttons.count_ones(), self.motion)
    }

    // true when the stick just finished the motion, or there is none. `at` gives the stick's entry
    // (stick_entry) that many frames ago, 0 for nothing known
    pub fn motion_done(&self, at: &dyn Fn(usize) -> i32) -> bool {
        let Some(motion) = self.motion else { return true };
        let steps = MOTIONS[motion].1;
        read_steps(steps, steps.len(), 1, 0, at) || read_steps(steps, steps.len(), -1, 0, at)
    }
}

// the stick as a numpad direction on screen (6 = right), by the game's own special command angles
pub fn stick_direction(x: f32, y: f32) -> i32 {
    if (x * x + y * y).sqrt() < STICK_DEAD_ZONE {
        return 5;
    }
    let (left, middle, right) = match x.abs().atan2(y).to_degrees() {
        a if a <= 32.5 => return 8,
        a if a <= 57.5 => (7, 8, 9),
        a if a <= 122.5 => (4, 5, 6),
        a if a <= 153.5 => (1, 2, 3),
        _ => return 2
    };
    if x > 0.0 { right } else if x < 0.0 { left } else { middle }
}

// one frame of the stick's history: its direction, negative if the fighter faced left as the stick got
// there. a direction that's kept keeps its sign, so a dash that turns the fighter round doesn't change it
pub fn stick_entry(direction: i32, faces_right: bool, last: i32) -> i32 {
    if last.abs() == direction {
        last
    } else if faces_right {
        direction
    } else {
        -direction
    }
}

// a screen direction as the fighter sees it: left and right swapped when they face left
fn seen(entry: i32, lr: i32) -> i32 {
    match entry.abs() {
        0 => 0,
        direction if lr > 0 => direction,
        direction => direction + [2, 0, -2][(direction as usize - 1) % 3]
    }
}

// a diagonal between its own two sides can be skipped (2 to 6 without the 3)
fn can_skip(steps: &[u8], step: usize) -> bool {
    step > 0 && step + 1 < steps.len()
    && matches!(steps[step], 1 | 3)
    && matches!((steps[step - 1], steps[step + 1]), (2, 4) | (4, 2) | (2, 6) | (6, 2))
}

// reads the first `count` steps backwards from `from` frames ago, for a fighter who faced `lr` at the first
fn read_steps(steps: &[u8], count: usize, lr: i32, from: usize, at: &dyn Fn(usize) -> i32) -> bool {
    let Some(step) = count.checked_sub(1) else { return true };
    let is_taps = steps.contains(&5);
    let is_last = count == steps.len();
    let is_step = |age: usize| seen(at(age), lr) == steps[step] as i32;
    let life = if is_last { MOTION_LIFE } else { STEP_LIFE };
    let found = (from..=from + life).find(|age| is_step(*age)).map_or(false, |age| {
        // the stick went back to the middle for too long on the way
        if !is_taps && !is_last && (from..age).filter(|age| at(*age).abs() == 5).count() > NEUTRAL_LIFE {
            return false;
        }
        if step == 0 {
            // which way forward was, and for a double tap, that the first one was a tap, not a hold
            return at(age).signum() == lr && (!is_taps || (age..=age + STEP_LIFE).any(|age| !is_step(age)));
        }
        read_steps(steps, step, lr, age + 1, at)
    });
    found || (can_skip(steps, step) && read_steps(steps, step, lr, from, at))
}
