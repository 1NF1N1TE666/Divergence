use super::*;

// claude code: rand_eff mode. every hitbox a fighter owns (their own, their articles', items they hold or threw) and every throw
// gets a collision attribute rolled evenly from LilyLavender's list (ssbu-mod-workshop episode03 CollisionAttributeList.md),
// death and deathball included, minus copies of others and ones only made for one move. the sound stays the move's own.
// ones that need more than the attribute get it in rand_eff_values
unsafe fn is_rand_eff_on() -> bool {
    config::modes().rand_eff
}

const RAND_EFFS: [u64; 57] = [
    hash40("collision_attr_aura"),
    hash40("collision_attr_bind"),
    hash40("collision_attr_bind_extra"),
    hash40("collision_attr_bury"),
    hash40("collision_attr_bury_r"),
    hash40("collision_attr_coin"),
    hash40("collision_attr_curse_poison"),
    hash40("collision_attr_cutup"),
    hash40("collision_attr_cutup_metal"),
    hash40("collision_attr_cutup_poison"),
    hash40("collision_attr_death"),
    hash40("collision_attr_deathball"),
    hash40("collision_attr_deathscythe"),
    hash40("collision_attr_deep_sleep"),
    hash40("collision_attr_elec"),
    hash40("collision_attr_elec_whip"),
    hash40("collision_attr_fire"),
    hash40("collision_attr_fist_down"),
    hash40("collision_attr_fist_down2"),
    hash40("collision_attr_fist_down3"),
    hash40("collision_attr_flower"),
    hash40("collision_attr_grass"),
    hash40("collision_attr_grudge"),
    hash40("collision_attr_head_mushroom"),
    hash40("collision_attr_ice"),
    hash40("collision_attr_ink_hit"),
    hash40("collision_attr_item_hammer"),
    hash40("collision_attr_lay"),
    hash40("collision_attr_magic"),
    hash40("collision_attr_mario_local_coin"),
    hash40("collision_attr_marth_shield_breaker"),
    hash40("collision_attr_none"),
    hash40("collision_attr_normal"),
    hash40("collision_attr_normal_poison"),
    hash40("collision_attr_palutena_bullet"),
    hash40("collision_attr_paralyze"),
    hash40("collision_attr_paralyze_ghost"),
    hash40("collision_attr_pierce"),
    hash40("collision_attr_pit_fall"),
    hash40("collision_attr_punch"),
    hash40("collision_attr_purple"),
    hash40("collision_attr_rush"),
    hash40("collision_attr_saving"),
    hash40("collision_attr_saving_ken"),
    hash40("collision_attr_search"),
    hash40("collision_attr_sleep"),
    hash40("collision_attr_sleep_ex"),
    hash40("collision_attr_slip"),
    hash40("collision_attr_stab"),
    hash40("collision_attr_sting"),
    hash40("collision_attr_sting_bowarrow"),
    hash40("collision_attr_sting_flash"),
    hash40("collision_attr_stop"),
    hash40("collision_attr_taiyo_hit"),
    hash40("collision_attr_turn"),
    hash40("collision_attr_water"),
    hash40("collision_attr_whip"),
];

// these do nothing without a value set on the hitbox after it's made (rand_eff_values). throws can't carry one
const POISON_EFFS: [u64; 3] = [hash40("collision_attr_curse_poison"), hash40("collision_attr_cutup_poison"), hash40("collision_attr_normal_poison")];
const CRUMPLE_EFFS: [u64; 2] = [hash40("collision_attr_saving"), hash40("collision_attr_saving_ken")];
const INK_EFF: u64 = hash40("collision_attr_ink_hit");
// Inkling's own ink for damage: 10 on the rapid jab, about 15 a point up to 8 damage, then level around 120
const INK_PER_DAMAGE: f32 = 15.0;
const INK_MIN: f32 = 10.0;
const INK_MAX: f32 = 120.0;

// true for a hitbox a fighter owns: theirs, or one whose object traces back to them
unsafe fn is_fighter_owned(boma: &mut BattleObjectModuleAccessor) -> bool {
    hit_owner(boma.battle_object_id).is_some()
}

// the collision attribute a hitbox or throw gets, None with the mode off or for one no fighter owns
pub unsafe fn rand_eff(boma: &mut BattleObjectModuleAccessor, is_throw: bool) -> Option<u64> {
    if !is_rand_eff_on() || !is_fighter_owned(boma) {
        return None;
    }
    loop {
        let attr = RAND_EFFS[smash::app::sv_math::rand(hash40("fighter"), RAND_EFFS.len() as i32) as usize];
        if !is_throw || !(POISON_EFFS.contains(&attr) || CRUMPLE_EFFS.contains(&attr) || attr == INK_EFF) {
            return Some(attr);
        }
    }
}

// the value a rolled attribute works by, set on a hitbox once it's made
pub unsafe fn rand_eff_values(boma: &mut BattleObjectModuleAccessor, id: i32, attr: u64, damage: f32) {
    if POISON_EFFS.contains(&attr) {
        // Joker's Eiha: 361 frames, a tick every 45, 1.0 damage each (HDR's element mode uses the same)
        AttackModule::set_poison_param(boma, id, 361, 45, 1.0, false);
    } else if CRUMPLE_EFFS.contains(&attr) {
        // Focus Attack's level, rolled evenly from 1 to 3: 1 doesn't crumple, 3 crumples longest. anyone's hitbox can hold it
        let level = *FIGHTER_RYU_SAVING_LV_1 + smash::app::sv_math::rand(hash40("fighter"), *FIGHTER_RYU_SAVING_LV_TERM);
        AttackModule::set_attack_level(boma, id, level as u8);
    } else if attr == INK_EFF {
        // the colour comes from the attacker's costume slot by itself
        AttackModule::set_ink_value(boma, id, (damage * INK_PER_DAMAGE).clamp(INK_MIN, INK_MAX));
    }
}
