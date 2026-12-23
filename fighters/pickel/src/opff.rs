use super::*;
use globals::*;

extern "C" {
    #[link_name = "_ZN3app25FighterSpecializer_Pickel32get_init_weapon_durability_paramENS_28FighterPickelCraftWeaponKindENS_25FighterPickelMaterialKindE"]
    fn get_init_weapon_durability_param(tool: FighterPickelCraftWeaponKind, material: FighterPickelMaterialKind) -> f32;
}

#[skyline::from_offset(0xf063a0)]
extern "C" fn set_material_num(boma: *mut BattleObjectModuleAccessor, material: i32, amount: i32);

pub unsafe fn perma_tool(boma: *mut BattleObjectModuleAccessor) -> Option<(&'static str, i32)> {
    [
        ("perma_none", *FIGHTER_PICKEL_MATERIAL_KIND_WOOD),
        ("perma_wood", *FIGHTER_PICKEL_MATERIAL_KIND_WOOD),
        ("perma_stone", *FIGHTER_PICKEL_MATERIAL_KIND_STONE),
        ("perma_iron", *FIGHTER_PICKEL_MATERIAL_KIND_IRON),
        ("perma_gold", *FIGHTER_PICKEL_MATERIAL_KIND_GOLD),
        ("perma_diamond", *FIGHTER_PICKEL_MATERIAL_KIND_DIAMOND),
    ].iter().copied().find(|(edit, _)| config::has_edit(boma, edit))
}

unsafe fn perma_tools(fighter: &mut L2CFighterCommon) {
    let boma = fighter.boma();
    let Some((edit, material)) = perma_tool(boma) else { return };
    boma.set_int(2, *FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_TABLE_RECREATE_FRAME);
    if ArticleModule::is_exist(boma, *FIGHTER_PICKEL_GENERATE_ARTICLE_TABLE) {
        ArticleModule::remove_exist(boma, *FIGHTER_PICKEL_GENERATE_ARTICLE_TABLE, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    }
    if !config::has_live_edit(boma, edit) {
        return;
    }
    let material = FighterPickelMaterialKind(material);
    for tool in 0..*FIGHTER_PICKEL_CRAFT_WEAPON_KIND_NUM {
        let tool = FighterPickelCraftWeaponKind(tool);
        let durability = if edit == "perma_none" { 0.0 } else { get_init_weapon_durability_param(tool, material) };
        FighterSpecializer_Pickel::set_craft_weapon_param(fighter.battle_object as *mut Fighter, tool, material, durability);
    }
}

unsafe fn perma_materials(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_materials") {
        return;
    }
    let max = |boma: &mut BattleObjectModuleAccessor, param: u64| WorkModule::get_param_int(boma, hash40("param_private"), param);
    let normal = max(boma, hash40("material_normal_max")) / 4;
    for (material, amount) in [
        (*FIGHTER_PICKEL_MATERIAL_KIND_GRADE_1, normal),
        (*FIGHTER_PICKEL_MATERIAL_KIND_WOOD, normal),
        (*FIGHTER_PICKEL_MATERIAL_KIND_STONE, normal),
        (*FIGHTER_PICKEL_MATERIAL_KIND_IRON, normal),
        (*FIGHTER_PICKEL_MATERIAL_KIND_GOLD, max(boma, hash40("material_gold_max"))),
        (*FIGHTER_PICKEL_MATERIAL_KIND_RED_STONE, max(boma, hash40("material_red_stone_max"))),
        (*FIGHTER_PICKEL_MATERIAL_KIND_DIAMOND, max(boma, hash40("material_diamond_max"))),
    ].iter().copied() {
        if boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_MATERIAL_NUM_GRADE_1 + material) != amount {
            set_material_num(boma, material, amount);
        }
    }
}

unsafe fn no_materials(boma: &mut BattleObjectModuleAccessor) {
    if !hooks::has_no_materials(boma) || !config::is_in_play(boma) {
        return;
    }
    for material in 0..*FIGHTER_PICKEL_MATERIAL_KIND_NUM {
        if boma.get_int(*FIGHTER_PICKEL_INSTANCE_WORK_ID_INT_MATERIAL_NUM_GRADE_1 + material) > 0 {
            set_material_num(boma, material, 0);
        }
    }
}

unsafe extern "C" fn pickel_frame(fighter: &mut L2CFighterCommon) {
    perma_tools(fighter);
    perma_materials(fighter.boma());
    no_materials(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, pickel_frame);
}
