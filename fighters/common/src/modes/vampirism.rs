use super::*;

// claude code: vampirism mode. damage a hitbox deals to a fighter heals the fighter who owns it (articles, projectiles and
// items they threw resolve to them, hit_owner) by config.toml's percent of it, all of it
// if none is given. a move's own lifesteal still heals on top. hits into a shield,
// on themselves and from hazards heal nothing
pub unsafe fn is_vampirism_on() -> bool {
    config::modes().vampirism.is_some()
}

// a hit landed (collision_hit_hook): its owner heals their share of its damage
pub unsafe fn vampirism_hit(attacker_id: u32, foe_id: u32, damage: f32) {
    let Some(share) = config::modes().vampirism else { return };
    let (Some(foe), Some(owner_id)) = (active_fighter(foe_id), hit_owner(attacker_id)) else { return };
    if damage <= 0.0 || owner_id == foe_id
    || is_shielding(foe) {
        return;
    }
    // a negative amount heals
    DamageModule::heal(sv_battle_object::module_accessor(owner_id), -damage * share, 0);
}
