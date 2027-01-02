use super::*;

// claude code: float mode. Peach's float for everyone but Peach and Daisy, after Dionysus's float template
// (dionysus_api::float takes only Dionysus clones, so its rules run here on vanilla statuses): hold jump past the
// top of a jump, or hold it and press down at any height (auto-float), to hang in the air up to 150 frames, or as long
// as it's held with float.perma. down held into a jump floats right off the ground. letting go of jump with the
// stick not up, the time running out, landing, or any status but a jump, fall or aerial ends it; aerials keep it
// going. one float per airtime: landing gives it back, a hit doesn't. gravity is off while it lasts, like her float's
// own energies.
// a super jump's down flick (general_statuses/air.rs) doesn't float: down has to be pressed again
// her levitation effects (effect_fuwafuwa: peach_levitation / daisy_levitation), by FloatEffect, as merged into
// ef_common.eff
const FLOAT_EFFECTS: [&str; 2] = ["sys_peach_levitation", "sys_daisy_levitation"];

// Peach's and Daisy's own time limit, read as their float starts (param_private's uniq_float_float_frame)
const PARAM_PRIVATE: u64 = hash40("param_private");
const FLOAT_FRAME: u64 = hash40("uniq_float_float_frame");

// Peach's and Daisy's param override (their lib.rs): a permanent float gets more frames than a match has
pub unsafe fn float_params(_boma: *mut BattleObjectModuleAccessor, owner: *mut BattleObjectModuleAccessor, param_type: u64, param_hash: u64) -> Option<config::Param> {
    // true when this fighter's float never runs out of time: by float.perma, or by Peach's and Daisy's perma_float edit
    if param_type == PARAM_PRIVATE && param_hash == FLOAT_FRAME && (config::modes().float_perma || config::has_edit(owner, "perma_float")) {
        return Some(config::Param::Int(i32::MAX));
    }
    None
}

// the statuses a float goes on through
unsafe fn float_statuses() -> [i32; 5] {
    [
        *FIGHTER_STATUS_KIND_JUMP,
        *FIGHTER_STATUS_KIND_JUMP_AERIAL,
        *FIGHTER_STATUS_KIND_FALL,
        *FIGHTER_STATUS_KIND_FALL_AERIAL,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ]
}

// every frame (opff.rs): starts the float on its input, holds it while that's held and the time lasts, ends it otherwise
pub unsafe extern "C" fn float_fighter_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    // true when this fighter floats by the mode
    if !(config::modes().float.is_some() && !is_results_screen() && boma.is_fighter()
    && boma.kind() != *FIGHTER_KIND_PEACH && boma.kind() != *FIGHTER_KIND_DAISY) {
        return;
    }
    let object: *mut BattleObject = boma.object();
    if !boma.is_situation(*SITUATION_KIND_AIR) {
        VarModule::off_flag(object, vars::common::instance::FLOAT_USED);
    }
    if !VarModule::is_flag(object, vars::common::instance::FLOAT_ON) {
        // true when her input starts a float: in the air in a jump or fall, this airtime's float unused, no attack pressed, and
        // jump held with the stick down, or falling with jump held or the stick up as far as a jump. CPUs never float
        {
            let boma = fighter.boma();
            let object: *mut BattleObject = boma.object();
            let can_float = if !boma.is_situation(*SITUATION_KIND_AIR)
            || !boma.is_status_one_of(&float_statuses())
            || boma.is_status(*FIGHTER_STATUS_KIND_ATTACK_AIR)
            || VarModule::is_flag(object, vars::common::instance::FLOAT_USED)
            || boma.is_button_trigger(Buttons::Attack)
            || function_hooks::is_cpu(boma) {
                false
            } else {
                let is_jump_held = boma.is_button_on(Buttons::Jump);
                let squat_stick_y = fighter.get_param_float("common", "squat_stick_y");
                let mut is_down = fighter.left_stick_y() <= squat_stick_y;
                if boma.is_status(*FIGHTER_STATUS_KIND_JUMP) && VarModule::is_flag(object, vars::common::status::SUPER_JUMP) {
                    is_down = is_down && fighter.prev_left_stick_y() > squat_stick_y;
                }
                if is_jump_held && is_down {
                    true
                } else {
                    let is_up = WorkModule::is_enable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL)
                        && fighter.left_stick_y() >= fighter.get_param_float("common", "jump_stick_y");
                    (is_jump_held || is_up) && KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) < 0.0
                }
            };
            if !can_float {
                return;
            }
        }
        // starts the float: the fall stops, and a jump turns into its fall
        {
            let boma = fighter.boma();
            let object: *mut BattleObject = boma.object();
            VarModule::on_flag(object, vars::common::instance::FLOAT_ON);
            VarModule::on_flag(object, vars::common::instance::FLOAT_USED);
            VarModule::set_int(object, vars::common::instance::FLOAT_FRAME, VarModule::get_int(fighter.battle_object, vars::common::tuning::FLOAT_FRAMES));
            // a float started as a jump leaves the ground is set just above it, so it doesn't land at once
            if boma.is_status(*FIGHTER_STATUS_KIND_JUMP) && boma.status_frame() <= 1 {
                let mut pos = *PostureModule::pos(boma);
                let start = Vector2f::new(pos.x, pos.y);
                let ray = Vector2f::new(0.0, -VarModule::get_float(fighter.battle_object, vars::common::tuning::FLOAT_GROUND_REACH));
                if let Some((floor, _)) = ray_hit(boma, &start, &ray) {
                    pos.y = pos.y.max(floor.y + VarModule::get_float(fighter.battle_object, vars::common::tuning::FLOAT_GROUND_Y));
                    PostureModule::set_pos(boma, &pos);
                }
            }
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
            if boma.is_status(*FIGHTER_STATUS_KIND_JUMP) {
                boma.change_status_req(*FIGHTER_STATUS_KIND_FALL, false);
            } else if boma.is_status(*FIGHTER_STATUS_KIND_JUMP_AERIAL) {
                boma.change_status_req(*FIGHTER_STATUS_KIND_FALL_AERIAL, false);
            }
        }
    }
    let in_float = boma.is_situation(*SITUATION_KIND_AIR) && boma.is_status_one_of(&float_statuses());
    // true while the float is held: the jump button down, or the stick up as far as a jump
    if !in_float || !(fighter.boma().is_button_on(Buttons::Jump)
    || fighter.left_stick_y() > fighter.get_param_float("common", "jump_stick_y"))
    || VarModule::get_int(object, vars::common::instance::FLOAT_FRAME) <= 0 {
        // ends the float. out of a fall or aerial, gravity comes back from a standstill; any other status set its own
        {
            let boma = fighter.boma();
            let object: *mut BattleObject = boma.object();
            VarModule::off_flag(object, vars::common::instance::FLOAT_ON);
            kill_kept(boma, vars::common::instance::FLOAT_EFFECT);
            if in_float {
                sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
                KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
            }
        }
        return;
    }
    // true when this fighter's float never runs out of time: by float.perma, or by Peach's and Daisy's perma_float edit
    if !(config::modes().float_perma || config::has_edit(boma, "perma_float")) {
        VarModule::dec_int(object, vars::common::instance::FLOAT_FRAME);
    }
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    if let Some(effect) = config::modes().float {
        let effect = FLOAT_EFFECTS[effect as usize];
        keep_effect(boma, vars::common::instance::FLOAT_EFFECT, effect, Hash40::new("top"), &Vector3f::zero(), &Vector3f::zero(), 1.0);
    }
}

// a fighter starting a match, or a training-mode reset: no float, the airtime's float unused
unsafe extern "C" fn float_fighter_start(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    // true when this fighter floats by the mode
    if !(config::modes().float.is_some() && !is_results_screen() && boma.is_fighter()
    && boma.kind() != *FIGHTER_KIND_PEACH && boma.kind() != *FIGHTER_KIND_DAISY) {
        return;
    }
    let object: *mut BattleObject = boma.object();
    VarModule::off_flag(object, vars::common::instance::FLOAT_ON);
    VarModule::off_flag(object, vars::common::instance::FLOAT_USED);
    VarModule::set_int(object, vars::common::instance::FLOAT_FRAME, 0);
    VarModule::set_int(object, vars::common::instance::FLOAT_EFFECT, 0);
}

pub fn install() {
    smashline::Agent::new("fighter")
        .on_start(float_fighter_start)
        .on_init(float_fighter_start)
        .install();
}
