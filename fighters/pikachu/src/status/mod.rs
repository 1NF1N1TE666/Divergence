use super::*;
use globals::*;

pub fn install(agent: &mut Agent) {}

// claude code: Close Combat on Skull Bash passes through what it hits and hits only once. The game itself
// sends a Skull Bash that lands a hit to SPECIAL_S_END; END's pre sends it straight back into the attack
// (nothing of END runs). The attack's init starts the flight over, so speed and motion frame are saved
// first and put back once main has run. Its ACMD leaves the box out from then on.
#[derive(Clone, Copy)]
struct Dash {
    saved: bool,
    stop: (f32, f32),
    gravity: f32,
    frame: f32
}

const NO_DASH: Dash = Dash { saved: false, stop: (0.0, 0.0), gravity: 0.0, frame: 0.0 };

static mut DASHES: [Dash; 8] = [NO_DASH; 8];
static mut SPENT: [bool; 8] = [false; 8];

// this fighter's entry slot, 0 to 7
unsafe fn entry(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, 7) as usize
}

// true once this Skull Bash has landed its hit
pub unsafe fn close_combat_spent(boma: *mut BattleObjectModuleAccessor) -> bool {
    SPENT[entry(boma)]
}

// a new Skull Bash has its hit again
unsafe extern "C" fn close_combat_start_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    SPENT[entry(fighter.module_accessor)] = false;
    DASHES[entry(fighter.module_accessor)] = NO_DASH;
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_SPECIAL_S)(fighter)
}

// saves the flight and sends a hit straight back into it
unsafe extern "C" fn close_combat_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let attack = *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_ATTACK;
    if StatusModule::prev_status_kind(boma, 0) != attack || !WorkModule::is_flag(boma, *FIGHTER_PIKACHU_STATUS_WORK_ID_FLAG_SKULL_BASH_HIT) {
        return smashline::original_status(Pre, fighter, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_END)(fighter);
    }
    let stop = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) as *mut smash::app::KineticEnergy;
    let gravity = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) as *mut smash::app::KineticEnergy;
    DASHES[entry(boma)] = Dash {
        saved: true,
        stop: (lua_bind::KineticEnergy::get_speed_x(stop), lua_bind::KineticEnergy::get_speed_y(stop)),
        gravity: lua_bind::KineticEnergy::get_speed_y(gravity),
        frame: MotionModule::frame(boma)
    };
    SPENT[entry(boma)] = true;
    StatusModule::set_status_kind_interrupt(boma, attack);
    1.into()
}

// vanilla main, then the saved flight restored
unsafe extern "C" fn close_combat_attack_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let main = smashline::original_status(Main, fighter, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_ATTACK)(fighter);
    let boma = fighter.module_accessor;
    let dash = DASHES[entry(boma)];
    if dash.saved {
        DASHES[entry(boma)].saved = false;
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, dash.stop.0, dash.stop.1);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, dash.gravity);
        MotionModule::set_frame(boma, dash.frame, false);
    }
    main
}

// installs the Close Combat status changes (for Custom::statuses)
pub unsafe fn close_combat(fighter: &mut L2CFighterCommon) {
    SPENT[entry(fighter.module_accessor)] = false;
    DASHES[entry(fighter.module_accessor)] = NO_DASH;
    config::custom_status(fighter, Special::Side, *FIGHTER_STATUS_KIND_SPECIAL_S, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, close_combat_start_main as *const ());
    config::custom_status(fighter, Special::Side, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, close_combat_end_pre as *const ());
    config::custom_status(fighter, Special::Side, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_ATTACK, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, close_combat_attack_main as *const ());
}

// claude code: Flaming Straight Lunge on Skull Bash passes through what it hits (Close Combat's way back into
// the attack) and can hit again 8 frames later. From the end blast on (motion frame 35) a hit ends it as usual.
static mut RESUME: [f32; 8] = [0.0; 8];

// the motion frame the boxes come back on after a pass-through, 0 before one
pub unsafe fn flaming_resume(boma: *mut BattleObjectModuleAccessor) -> f32 {
    RESUME[entry(boma)]
}

// a new Skull Bash starts with its boxes on
unsafe extern "C" fn flaming_start_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    RESUME[entry(fighter.module_accessor)] = 0.0;
    close_combat_start_main(fighter)
}

// sets when the boxes come back (8 game frames at the flight's .81 rate), then passes through
unsafe extern "C" fn flaming_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let frame = MotionModule::frame(boma);
    if frame >= 35.0 {
        return smashline::original_status(Pre, fighter, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_END)(fighter);
    }
    RESUME[entry(boma)] = frame + 10.0;
    close_combat_end_pre(fighter)
}

// installs the Flaming Straight Lunge status changes (for Custom::statuses)
pub unsafe fn flaming(fighter: &mut L2CFighterCommon) {
    close_combat(fighter);
    RESUME[entry(fighter.module_accessor)] = 0.0;
    config::custom_status(fighter, Special::Side, *FIGHTER_STATUS_KIND_SPECIAL_S, *LUA_SCRIPT_STATUS_FUNC_STATUS_MAIN, flaming_start_main as *const ());
    config::custom_status(fighter, Special::Side, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, flaming_end_pre as *const ());
}

// claude code: Relentless Rollout on Skull Bash passes through everything it hits and hits again: Close
// Combat's way back into the attack, with the box off (flaming_resume) for 3 game frames, 2 motion frames.
unsafe extern "C" fn relentless_end_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    RESUME[entry(boma)] = MotionModule::frame(boma) + 2.0;
    close_combat_end_pre(fighter)
}

// installs the Relentless Rollout status changes (for Custom::statuses)
pub unsafe fn relentless(fighter: &mut L2CFighterCommon) {
    flaming(fighter);
    config::custom_status(fighter, Special::Side, *FIGHTER_PIKACHU_STATUS_KIND_SPECIAL_S_END, *LUA_SCRIPT_STATUS_FUNC_STATUS_PRE, relentless_end_pre as *const ());
}
