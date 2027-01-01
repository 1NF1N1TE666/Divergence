// Mewtwo's Shadow Ball: installs its crosses' scripts, and lets the piercing ones go through foes.

use super::*;
use config::Special;
use fighters::common::function_hooks::article_clones;

mod acmd;

// the game's own answer to a hit: the burst, its sound, and the ball marked as gone (main 0x344ee80)
const ON_ATTACK: usize = 0x344ee80;
// the mark, in the weapon object
const GONE: usize = 0x3bc8;
// the collision kinds: a hit on a foe or shield, and a clash with another attack
const HIT: u32 = 0x13;
const CLASH: u32 = 0x4;

// a ball that goes through foes: the usual answer without the mark. the other blasts have is_penetration in their params
unsafe extern "C" fn piercing_on_attack(vtable: u64, weapon: *mut u8, collision: u32) -> u64 {
    let on_attack: extern "C" fn(u64, *mut u8, u32) -> u64 = std::mem::transmute(skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) as usize + ON_ATTACK);
    let result = on_attack(vtable, weapon, collision);
    if collision & HIT != 0 && collision & CLASH == 0 {
        *weapon.add(GONE) = 0;
    }
    result
}

// installs this file's scripts
pub fn install() {
    let kinds = article_clones::register(*FIGHTER_KIND_MEWTWO, "mewtwo", *WEAPON_KIND_MEWTWO_SHADOWBALL, Special::Neutral, &[(2, "shadowball_c2"), (3, "shadowball_c3"), (4, "shadowball_c4"), (5, "shadowball_c5"), (6, "shadowball_c6"), (7, "shadowball_c7")]);
    for (number, kind) in kinds {
        if kind >= 0 && [2, 3, 7].contains(&number) {
            smashline::replace_weapon_vtable(kind, smashline::WeaponVtableSlot::WeaponOnAttackMask, piercing_on_attack as *const () as usize);
        }
    }

    let agent = &mut config::agent("mewtwo_shadowball_c2");
    acmd::install_c2(agent);
    agent.install();

    let agent = &mut config::agent("mewtwo_shadowball_c3");
    acmd::install_c3(agent);
    agent.install();

    let agent = &mut config::agent("mewtwo_shadowball_c4");
    acmd::install_c4(agent);
    agent.install();

    let agent = &mut config::agent("mewtwo_shadowball_c5");
    acmd::install_c5(agent);
    agent.install();

    let agent = &mut config::agent("mewtwo_shadowball_c6");
    acmd::install_c6(agent);
    agent.install();

    let agent = &mut config::agent("mewtwo_shadowball_c7");
    acmd::install_c7(agent);
    agent.install();
}
