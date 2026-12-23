// claude code: modes, roster-wide systems a player turns on in config.toml ([modes], src/config), rolled again as each
// match loads (match_setup_hook_divergence). one file per mode; what several of them use is here. every mode's code is always
// installed and checks its own switch first, so a mode that's off changes nothing
use super::*;

pub mod aura;
pub mod crit;
pub mod float;
pub mod model;
pub mod monado_arts;
pub mod rand_angle;
pub mod rand_eff;
pub mod rand_stats;
pub mod turbo;
pub mod vampirism;
pub mod witch_time;

// true on the results screen. its fighters run their frames too, and the modes are only for the match
unsafe fn is_results_screen() -> bool {
    let manager = function_hooks::fighter_manager();
    !manager.is_null() && lua_bind::FighterManager::is_result_mode(manager)
}

// the fighter with this object id. None if it's gone, or isn't a fighter
unsafe fn active_fighter(id: u32) -> Option<&'static mut BattleObjectModuleAccessor> {
    if id == *BATTLE_OBJECT_ID_INVALID as u32 || !sv_battle_object::is_active(id)
    || sv_battle_object::category(id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return None;
    }
    Some(&mut *sv_battle_object::module_accessor(id))
}

// the fighter a hitbox's object traces back to, itself if it's one
unsafe fn hit_owner(attacker_id: u32) -> Option<u32> {
    if !sv_battle_object::is_active(attacker_id) {
        return None;
    }
    let owner = if sv_battle_object::category(attacker_id) == *BATTLE_OBJECT_CATEGORY_FIGHTER {
        attacker_id
    } else {
        TeamModule::team_owner_id(sv_battle_object::module_accessor(attacker_id)) as u32
    };
    active_fighter(owner).map(|_| owner)
}

// true while a fighter is KO'd or waiting to come back
pub unsafe fn is_out(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_STANDBY])
}

// true while a fighter is in shield, or a hit is on it
unsafe fn is_shielding(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_status_one_of(&[*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD, *FIGHTER_STATUS_KIND_GUARD_DAMAGE])
}

// a kinetic energy's speed, (0, 0) while it's off
unsafe fn energy_speed(boma: &mut BattleObjectModuleAccessor, id: i32) -> (f32, f32) {
    if !KineticModule::is_enable_energy(boma, id) {
        return (0.0, 0.0);
    }
    let energy = KineticModule::get_energy(boma, id) as *mut smash::app::KineticEnergy;
    (lua_bind::KineticEnergy::get_speed_x(energy), lua_bind::KineticEnergy::get_speed_y(energy))
}

// plays a sound effect on the fighter
unsafe fn play_sound(boma: &mut BattleObjectModuleAccessor, sound: &str) {
    SoundModule::play_se(boma, Hash40::new(sound), true, false, false, false, enSEType(0));
}

// an effect that follows a bone. 0 if it didn't spawn
unsafe fn follow_effect(boma: &mut BattleObjectModuleAccessor, effect: &str, joint: Hash40, pos: &Vector3f, rot: &Vector3f, size: f32) -> u32 {
    EffectModule::req_follow(boma, Hash40::new(effect), joint, pos, rot, size, false, 0, 0, 0, 0, 0, false, false) as u32
}

// keeps an effect on a bone, its handle in the work int `id`: one that ended or was cut off (status change, hitlag) is asked
// for again. gives the handle, 0 if it didn't spawn
unsafe fn keep_effect(boma: &mut BattleObjectModuleAccessor, id: i32, effect: &str, joint: Hash40, pos: &Vector3f, rot: &Vector3f, size: f32) -> u32 {
    let kept = VarModule::get_int(boma.object(), id) as u32;
    if kept != 0 && EffectModule::is_exist_effect(boma, kept) {
        return kept;
    }
    let handle = follow_effect(boma, effect, joint, pos, rot, size);
    VarModule::set_int(boma.object(), id, handle as i32);
    handle
}

// kill the effect whose handle is in work int `id`, and clear it
unsafe fn kill_kept(boma: &mut BattleObjectModuleAccessor, id: i32) {
    let handle = VarModule::get_int(boma.object(), id) as u32;
    if handle != 0 {
        EffectModule::kill(boma, handle, false, false);
        VarModule::set_int(boma.object(), id, 0);
    }
}

// whether a mode changes jump heights, or gravity with them, so the jump speeds need working out again
pub unsafe fn rebuilds_jumps(boma: &mut BattleObjectModuleAccessor) -> bool {
    monado_arts::monado_rebuilds_jumps(boma) || rand_stats::rand_stats_rebuilds_jumps(boma)
}

// a hit landed: Witch Time notes it, vampirism heals, and a crit shows
#[skyline::hook(offset = 0x67a7b0)]
unsafe extern "C" fn collision_hit_hook(manager: u64, attacker_id: u32, foe_id: u32, damage: f32, kind: i32, meteor: bool) -> u64 {
    if witch_time::is_witch_on() {
        witch_time::witch_hit(attacker_id, foe_id, damage);
    }
    if vampirism::is_vampirism_on() {
        vampirism::vampirism_hit(attacker_id, foe_id, damage);
    }
    let result = original!()(manager, attacker_id, foe_id, damage, kind, meteor);
    if crit::is_crit_on() {
        if let Some(foe) = active_fighter(foe_id) {
            if VarModule::has_var_module(foe.object()) {
                crit::crit_show(foe);
            }
        }
    }
    result
}

// the game's match setup, once as each match loads, before its fighters exist. KOs, training resets and sudden
// death stay inside the match, so they keep its modes
#[skyline::hook(offset = 0x14e58f0)]
unsafe extern "C" fn match_setup_hook_divergence(scene: u64) -> u64 {
    config::reload();
    monado_arts::monado_hud_layout();
    aura::aura_match_start();
    crate::hud_gauges::forget_cards();
    original!()(scene)
}

// installs every mode, and the hooks they share
pub fn install() {
    aura::install();
    monado_arts::install();
    witch_time::install();
    crit::install();
    float::install();
    rand_stats::install();
    skyline::install_hooks!(
        match_setup_hook_divergence,
        collision_hit_hook
    );
}
