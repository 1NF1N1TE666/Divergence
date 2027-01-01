// claude code: a reflector that gives the projectiles it sends back a hit of its own (Joker's and K. Rool's Paralyzing
// counters). the game reflects a projectile by multiplying its own damage: here the hitboxes it has out are written
// over as it changes sides, and the ones it makes later (its scripts can start over) as they are set (attack.rs)
use super::*;
use config::Special;

// one custom's hit. the projectile keeps its size, hitlag, sound level and effects
pub struct ReflectedHit {
    pub owner: i32,
    pub special: Special,
    pub number: u8,
    // the statuses the reflector is out in, so other ways to reflect (a Franklin Badge) stay as they are
    pub statuses: Vec<i32>,
    pub power: f32,
    pub angle: i32,
    pub kbg: i32,
    pub fkb: i32,
    pub bkb: i32,
    pub attr: u64,
    pub sound_attr: smash_rs::app::CollisionSoundAttr
}

static mut HITS: Vec<ReflectedHit> = Vec::new();

// the projectiles sent back with such a hit: their id, the reflecting fighter's id, the hit's place in HITS
static mut REFLECTED: Vec<(u32, u32, usize)> = Vec::new();

// adds a custom's hit, from its fighter's install
pub fn register(hit: ReflectedHit) {
    unsafe { HITS.push(hit) }
}

// writes the reflector's hit over a hitbox of a projectile it sent back. any other hitbox goes by untouched
pub unsafe fn rewrite(boma: &mut BattleObjectModuleAccessor, data: &mut smash_rs::app::AttackData) {
    let Some((_, owner, hit)) = REFLECTED.iter().find(|reflected| reflected.0 == boma.battle_object_id) else { return };
    // ids are used again: a new projectile under this one hasn't been reflected, or by someone else
    if ReflectModule::object_id(boma) as u32 != *owner {
        return;
    }
    let hit = &HITS[*hit];
    data.power = hit.power;
    data.vector = hit.angle;
    data.r_eff = hit.kbg;
    data.r_fix = hit.fkb;
    data.r_add = hit.bkb;
    data.no_scale = false;
    data.attr = smash_rs::phx::Hash40(hit.attr);
    data.sound_attr = hit.sound_attr;
}

// a projectile changes sides: inside the game's weapon attack callback (0x33a85c0), only on a reflect and right before
// the weapon takes its new team from ReflectModule (weapon vtable 28). x19 is the weapon
#[skyline::hook(offset = 0x33a865c, inline)]
unsafe fn weapon_reflected(ctx: &mut skyline::hooks::InlineCtx) {
    let boma = &mut *(*((ctx.registers[19].x() + 0x20) as *const *mut BattleObjectModuleAccessor));
    let id = boma.battle_object_id;
    REFLECTED.retain(|reflected| reflected.0 != id && sv_battle_object::is_active(reflected.0));
    let owner_id = ReflectModule::object_id(boma) as u32;
    if !sv_battle_object::is_active(owner_id) {
        return;
    }
    let owner = &mut *sv_battle_object::module_accessor(owner_id);
    if !owner.is_fighter() {
        return;
    }
    let status = StatusModule::status_kind(owner);
    let Some(hit) = HITS.iter().position(|hit| hit.owner == owner.kind()
        && hit.statuses.contains(&status)
        && config::custom_number(owner, hit.special) == hit.number) else { return };
    REFLECTED.push((id, owner_id, hit));
    // the damage is the counter's as it is: no reflect multiplier, no charge
    ReflectModule::set_attack_mul(boma, 1.0);
    AttackModule::set_power_mul(boma, 1.0);
    for id in 0..8 {
        if AttackModule::is_attack(boma, id, false) {
            let data = AttackModule::attack_data(boma, id, false) as *mut smash_rs::app::AttackData;
            rewrite(boma, &mut *data);
            crate::fighters::common::general_statuses::damage::mark_inescapable(boma, id, false);
        }
    }
}

// installs this file's hook
pub fn install() {
    skyline::install_hooks!(weapon_reflected);
}
