// specials a fighter loses while an edit or a mode keeps on for good what the special is for, or takes it away for good. the
// input is refused before the move starts: its transition term reads as off (function_hooks/transition.rs), so the status that
// would take it carries on, and a request that comes another way is dropped (filter_status_request,
// function_hooks/lua_bind_hook.rs)
use super::*;
use modes::deep_breathing::is_perma_breathing;
use modes::monado_arts::has_every_perma_art;

extern "C" {
    #[link_name = "_ZN3app25FighterSpecializer_Pickel13is_find_tableERNS_26BattleObjectModuleAccessorE"]
    fn is_find_table(boma: *mut BattleObjectModuleAccessor) -> bool;
}

// the refused specials, by generic special status and fighter. a new one is one more line here
unsafe fn is_special_refused(boma: &mut BattleObjectModuleAccessor, special: i32) -> bool {
    let kind = boma.kind();
    if special == *FIGHTER_STATUS_KIND_SPECIAL_N {
        if kind == *FIGHTER_KIND_SHULK { return has_every_perma_art(boma); }
        if kind == *FIGHTER_KIND_INKLING { return is_ink_refill(boma) && is_ink_fixed(boma); }
        if kind == *FIGHTER_KIND_PICKEL { return is_mining(boma) && config::has_edit(boma, "perma_materials"); }
    } else if special == *FIGHTER_STATUS_KIND_SPECIAL_LW {
        if kind == *FIGHTER_KIND_WIIFIT { return is_perma_breathing(boma); }
        if kind == *FIGHTER_KIND_CLOUD { return config::has_lone_edit(boma, "no_limit", "perma_limit"); }
        if kind == *FIGHTER_KIND_JACK { return config::has_lone_edit(boma, "no_arsene", "perma_arsene"); }
        if [*FIGHTER_KIND_PZENIGAME, *FIGHTER_KIND_PFUSHIGISOU, *FIGHTER_KIND_PLIZARDON].contains(&kind) { return config::has_edit(boma, "mon_lock"); }
    }
    false
}

// true when Inkling's neutral special would be the ink refill: on the ground with shield held (SpecialN's pre status) or with
// an empty tank (the check before SpecialN)
unsafe fn is_ink_refill(boma: &mut BattleObjectModuleAccessor) -> bool {
    boma.is_situation(*SITUATION_KIND_GROUND)
        && (boma.is_button_on(Buttons::Guard) || boma.get_float(*FIGHTER_INKLING_INSTANCE_WORK_ID_FLOAT_INK) <= 0.0)
}

// true when the ink can't change, full or empty, so refilling it does nothing
unsafe fn is_ink_fixed(boma: &mut BattleObjectModuleAccessor) -> bool {
    config::has_edit(boma, "perma_ink") || config::has_edit(boma, "no_ink")
}

// true when Steve's neutral special would mine, by the checks of SpecialN's pre status: on the ground, not putting a new table
// down (shield held) and with no table to craft at. a table with nothing to craft is left to mining_request
unsafe fn is_mining(boma: &mut BattleObjectModuleAccessor) -> bool {
    if !boma.is_situation(*SITUATION_KIND_GROUND) {
        return false;
    }
    let is_new_table = boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_TABLE_RECREATE_FRAME) == 0 && boma.is_button_on(Buttons::Guard);
    let is_crafting = boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_DISABLE_CRAFT_FRAME) <= 0 && is_find_table(boma);
    !is_new_table && !is_crafting
}

// Steve's mining statuses (SPECIAL_N1) become WAIT or FALL with perma_materials. SpecialN's pre status picks them, and so do his
// block statuses (SPECIAL_N3) when the button is still held on the ground or with no more blocks to place
pub unsafe fn mining_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> i32 {
    if boma.kind() != *FIGHTER_KIND_PICKEL
    || ![
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WAIT,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WALK,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_WALK_BACK,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP_SQUAT,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_JUMP_AERIAL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_FALL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_FALL_AERIAL,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_LANDING,
        *FIGHTER_PICKEL_STATUS_KIND_SPECIAL_N1_LANDING_LIGHT
    ].contains(&status_kind)
    || !config::has_edit(boma, "perma_materials") {
        return status_kind;
    }
    if boma.is_situation(*SITUATION_KIND_GROUND) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL }
}

// for the transition term check: true when `term` would start a refused special
pub unsafe fn is_term_refused(boma: &mut BattleObjectModuleAccessor, term: i32) -> bool {
    special_lock::special_of_term(term).map_or(false, |special| is_special_refused(boma, special))
}

// for every status request: None = refuse it, Some(kind) = change into kind
pub unsafe fn special_request(boma: &mut BattleObjectModuleAccessor, status_kind: i32) -> Option<i32> {
    if status_kind < *FIGHTER_STATUS_KIND_SPECIAL_N {
        return Some(status_kind);
    }
    if is_special_refused(boma, status_kind) {
        return None;
    }
    // Inkling's shield asks for the refill every frame special is held, and goes on as a shield when it's refused
    if boma.kind() == *FIGHTER_KIND_INKLING
    && status_kind == *FIGHTER_INKLING_STATUS_KIND_CHARGE_INK_START
    && is_ink_fixed(boma) {
        return None;
    }
    Some(mining_request(boma, status_kind))
}
