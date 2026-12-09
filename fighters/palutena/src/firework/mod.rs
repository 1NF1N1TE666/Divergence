// Celestial Firework's firework article: a smashline clone of Explosive Flame's weapon
use super::*;

mod status;

// claude code: Celestial Firework's firework (Sm4sh down custom 3, article scripts 9EBEF846 toss / 54732C8D
// explosion). A smashline clone of Explosive Flame's weapon (palutena_firework) that runs only this code. The
// clone has no motions, so the statuses count frames and set the boxes and effects themselves.
// FLY: starts 12 ahead and 5 up of Palutena (sheet rows 49, 50), rises 1.5 a frame for 27 frames (sheet group
// 19, read as this article: GUESS) with the toss box and a smoke trail (Villager's Lloid smoke,
// palutena_firework_trail, merged into her bank). EXPLODE: at the end of the rise, Sm4sh's
// 4-hit burst (hits on frames 1, 6, 11, 16), boxes cleared after 16 frames, removed at 20.
// Effects: Villager's firework sets, merged into romfs/effect/fighter/palutena/ef_palutena.eff
// (palutena_firework_bullet = Sm4sh FireworksSphere, palutena_firework + _spark = Sm4sh Fireworks)

// the article's generate id, handed out by smashline when install() clones it
pub static mut GENERATE: i32 = -1;
// WEAPON_KIND_PALUTENA_EXPLOSIVEFLAME
pub const ORIGINAL: i32 = 0x110;

// installs this file's hooks
pub fn install() {
    unsafe {
        GENERATE = smashline::clone_weapon("palutena", "firework", ORIGINAL, false).generate_id;
    }
    let agent = &mut config::agent("palutena_firework");
    status::install(agent);
    agent.install();
}
