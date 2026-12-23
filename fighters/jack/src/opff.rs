use super::*;
use globals::*;

const FIGHTER_JACK_INSTANCE_WORK_ID_FLOAT_REBEL_GAUGE: i32 = 0x4D;

unsafe fn perma_arsene(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_live_edit(boma, "perma_arsene") {
        return;
    }
    if boma.is_flag(*FIGHTER_JACK_INSTANCE_WORK_ID_FLAG_DOYLE_EXIST) {
        boma.set_float(100.0, FIGHTER_JACK_INSTANCE_WORK_ID_FLOAT_REBEL_GAUGE);
    } else {
        let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
        FighterSpecializer_Jack::add_rebel_gauge(boma, FighterEntryID(entry), 100.0);
    }
}

unsafe fn no_arsene(boma: &mut BattleObjectModuleAccessor) {
    if !config::has_lone_edit(boma, "no_arsene", "perma_arsene") || !config::is_in_play(boma) {
        return;
    }
    let gauge = boma.get_float(FIGHTER_JACK_INSTANCE_WORK_ID_FLOAT_REBEL_GAUGE);
    if gauge > 0.0 {
        let entry = boma.get_int(*FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
        FighterSpecializer_Jack::add_rebel_gauge(boma, FighterEntryID(entry), -gauge);
    }
}

unsafe extern "C" fn jack_frame(fighter: &mut L2CFighterCommon) {
    perma_arsene(fighter.boma());
    no_arsene(fighter.boma());
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, jack_frame);
}
