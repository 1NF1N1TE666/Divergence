// hdr: HDR's L2CFighterCommon global table indexes (dynamic/src/consts.rs)
pub mod globals {
    // 0x1
    pub const FIGHTER_KIND: i32 = 0x2;
    pub const OBJECT_ID: i32 = 0x3;
    pub const FIGHTER: i32 = 0x4;
    pub const MODULE_ACCESSOR: i32 = 0x5;
    // 0x6
    pub const INIT_STATUS_FUNC: i32 = 0x7;
    pub const IS_STOPPING: i32 = 0x8;
    pub const STATUS_KIND_INTERRUPT: i32 = 0x9;
    pub const PREV_STATUS_KIND: i32 = 0xA;
    pub const STATUS_KIND: i32 = 0xB;
    pub const STATUS_COUNT: i32 = 0xC;
    // 0xD
    pub const CURRENT_FRAME: i32 = 0xE;
    pub const CURRENT_FRAME2: i32 = 0xF;
    // 0x10
    // 0x11 func ptr
    // 0x12
    pub const SUB_STATUS3: i32 = 0x13;
    pub const SUB_STATUS2: i32 = 0x14;
    pub const SUB_STATUS: i32 = 0x15;
    pub const SITUATION_KIND: i32 = 0x16;
    pub const PREV_SITUATION_KIND: i32 = 0x17;
    pub const PREV_STATUS_FRAME: i32 = 0x18;
    // 0x19
    pub const STICK_X: i32 = 0x1A;
    pub const STICK_Y: i32 = 0x1B;
    pub const FLICK_X: i32 = 0x1C;
    pub const FLICK_Y: i32 = 0x1D;
    pub const FLICK_Y_DIR: i32 = 0x1E;
    pub const PAD_FLAG: i32 = 0x1F;
    pub const CMD_CAT1: i32 = 0x20;
    pub const CMD_CAT2: i32 = 0x21;
    pub const CMD_CAT3: i32 = 0x22;
    pub const CMD_CAT4: i32 = 0x23;
    // 0x24
    // 0x25
    // 0x26
    // 0x27
    // 0x28 some substatus
    pub const DASH_CALLBACK: i32 = 0x29;
    // 0x2A
    pub const CUSTOM_ROUTINE: i32 = 0x2B;
    // 0x2C
    // 0x2D
    // 0x2E
    // 0x2F
    // 0x30
    // 0x31
    // 0x32 some substatus
    pub const USE_SPECIAL_N_CALLBACK: i32 = 0x38;
    pub const USE_SPECIAL_S_CALLBACK: i32 = 0x39;
    pub const USE_SPECIAL_HI_CALLBACK: i32 = 0x3A;
    pub const USE_SPECIAL_LW_CALLBACK: i32 = 0x3B;
    pub const CHECK_SPECIAL_COMMAND: i32 = 0x3C;
    pub const WAZA_CUSTOMIZE_CONTROL: i32 = 0x3D;
    pub const STATUS_CHANGE_CALLBACK: i32 = 0x3E;
    pub const DAMAGE_MOTION_KIND_CALLBACK: i32 = 0x42;
    pub const THROW_F_STATUS_KIND: i32 = 0x45;
    pub const THROW_B_STATUS_KIND: i32 = 0x46;
    pub const THROW_HI_STATUS_KIND: i32 = 0x47;
    pub const THROW_LW_STATUS_KIND: i32 = 0x48;
    pub const DASH_POST_TRANSITION_CALLBACK: i32 = 0x57;
}

// hdr: VarModule IDs, laid out the way HDR lays out theirs (instance / status, flags / ints /
// floats). the ones without a claude code note are HDR's own
pub mod vars {
    pub mod common {
        // tuning numbers, loaded from TUNING_INTS and TUNING_FLOATS below when a fighter or article is made
        pub mod tuning {
            // ints
            pub const MAX_REQUESTS_PER_FRAME: i32 = 0x0110;
            pub const REPEAT_FRAME: i32 = 0x0111; // a held button is pressed again every this many frames
            pub const WALL_JUMP_LOCK_FRAMES: i32 = 0x0112; // frames after hitlag with no wall jump yet
            pub const WALL_JUMP_MAX: i32 = 0x0113; // claude code: standard wall jumps per airtime (FIGHTER_INSTANCE_WORK_ID_INT_WALL_JUMP_COUNT, raised by the WALL_JUMP status). the ones off a tether don't count and have no limit (air.rs)
            pub const GUESS_FRAMES: i32 = 0x0114; // frames from the throw's start the opponent can still guess it. the ones before it are the game's own input buffer (`precede`)
            pub const PARRY_HITLAG: i32 = 0x0115; // frames of hitlag on a successful parry, a shield cancel or a burst
            pub const BURST_START: i32 = 0x0117; // the first frame after a hit's hitlag that a burst or a shield cancel can come out on
            pub const EARLY_BUTTON_FRAME: i32 = 0x0118; // a motion's buttons may come this many frames before the stick gets there
            pub const UNDO_MOVE_FRAME: i32 = 0x0119; // a move one of the buttons started this recently is taken back when the input opens the menu
            pub const FLOAT_FRAMES: i32 = 0x011A;
            pub const CIRCLE_MENU_FRAME: i32 = 0x011B;
            pub const WHEEL_ZOOM_FRAME: i32 = 0x011C; // circle_menu_zoom_frame: the wheel opens out over this many frames
            pub const WHEEL_HOLD_FRAME: i32 = 0x011D;
            pub const WHEEL_FINISH_FRAME: i32 = 0x011E; // the art effect's ending frame (0x2d in Shulk's decide branch)
            pub const WHEEL_IMPOSSIBLE_HOLD_FRAME: i32 = 0x011F;
            pub const TAP_WAIT_FRAME: i32 = 0x0120; // Shulk's neutral_frame: a tapped art starts this long after the last tap
            pub const COVERED_FRAMES: i32 = 0x0121;
            pub const NEARER_FRAMES: i32 = 0x0122;
            pub const CRIT_RATE: i32 = 0x0123; // one hit in 8 (rate), at twice the damage
            pub const WITCH_SLOW_RATE: i32 = 0x0124; // slow_rate, base_slow_frame_max, base_slow_frame_min, damage_slow_rate_frame, slow_frame_max, recover_slow_frame
            pub const WITCH_FRAME_MAX: i32 = 0x0125;
            pub const WITCH_SELF_FRAME: i32 = 0x0126; // self_clock_effect_frame, screen_effect_fade_frame, the clock effect's length
            pub const HOLD_FRAMES: i32 = 0x0150; // how long a bury, stun or sleep holds on the ground
            // floats
            pub const SUPER_JUMP_MUL: i32 = 0x0110; // a super jump's height or distance is this many times the jump's own, and the other is divided by it
            pub const LAG_FRAME: i32 = 0x0111; // frames a grounded foe is stuck for: the crouch and the rise together
            pub const WALL_REACH: i32 = 0x0112;
            pub const GUESS_STICK: i32 = 0x0113; // how far the opponent's stick has to be tilted for a guess
            pub const RING_FRAMES: i32 = 0x0114; // the ring has to come out this close to the release: an earlier one is a stomp or a hop partway through the throw
            pub const SLAM_HIP_GAP: i32 = 0x0115; // how far over the thrower's hip a slammed foe's hip can be. slams have it under 7.5 as the ring comes out or as the throw hits, K. Rool's and Incineroar's up throws over 10 at both
            pub const OFFSTAGE_METEOR_DIV: i32 = 0x0116; // a throw that sends a foe down offstage has its knockback divided by this
            pub const WALL_ANGLE_MAX: i32 = 0x0117; // degrees off upright (Byleth's wall_angle_max is 69; this is 45). wall jumps share it (air::face_wall)
            pub const PLUNGE_RISE_MIN: i32 = 0x0118;
            pub const PLUNGE_HIT_WAIT: i32 = 0x0119;
            pub const PLUNGE_LANDED_HEIGHT: i32 = 0x011A;
            pub const PLUNGE_SPEED_MAX: i32 = 0x011B;
            pub const MIN_AURAPOWER: i32 = 0x011C; // param_aurapower: 0.66x at 0%, 1x at 65%, 1.67x at 190%, straight lines between, flat past the ends
            pub const MAX_AURAPOWER: i32 = 0x011D;
            pub const BASIS_DAMAGE: i32 = 0x011E;
            pub const MAX_DAMAGE: i32 = 0x011F;
            pub const HANDI_MAX: i32 = 0x0120; // Stock Aura, 4+ players at rank +2 / -2 (handi_max / handi_min). per rank and per half-player-count that's 0.085 off when ahead and 0.2 on when behind
            pub const HANDI_MIN: i32 = 0x0121;
            pub const BOTTOM: i32 = 0x0122; // the whole multiplier's floor and cap
            pub const CAP: i32 = 0x0123;
            pub const STOCK_EASE_FRAMES: i32 = 0x0124; // Stock Aura eases to a new value over 375 frames per half-player-count (750 at 4+ players)
            pub const MIN_SCALE: i32 = 0x0125; // param_aurascale: the hand effects' size, 0.4 at 0.6x Aura up to 1.2 at 1.35x
            pub const MIN_SCALE_AURA: i32 = 0x0126;
            pub const MAX_SCALE: i32 = 0x0127;
            pub const MAX_SCALE_AURA: i32 = 0x0128;
            pub const GRIP_REACH: i32 = 0x0129;
            pub const FLOAT_GROUND_REACH: i32 = 0x012A; // a float this close to the ground starts this high above it, both her own
            pub const FLOAT_GROUND_Y: i32 = 0x012B;
            pub const CIRCLE_MENU_STICK_VALUE: i32 = 0x012C;
            pub const SHIELD_ENDURE_MUL: i32 = 0x012D; // Shield's shield_endure_mul and shield_endure_regen_mul, on the common shield size and regen
            pub const SHIELD_ENDURE_REGEN_MUL: i32 = 0x012E;
            pub const SPECIAL_HI_HEIGHT_MUL: i32 = 0x012F; // Jump's jump_special_hi_height_mul
            pub const WHEEL_CAMERA_OFFSET: i32 = 0x0130;
            pub const WHEEL_ALPHA_OTHER: i32 = 0x0131;
            pub const WHEEL_ALPHA_IMPOSSIBLE: i32 = 0x0132;
            pub const WHEEL_HEIGHT: i32 = 0x0133;
            pub const WHEEL_TOP_CAMERA_OFFSET: i32 = 0x0134; // the pointed art's effect on top: Shulk's tick (main 0x11651e0) spawns it, then EffectModule vtable +0x360 (set_offset_to_camera_flat by kind) with -3.0
            pub const WHEEL_POINTED_CAMERA_OFFSET: i32 = 0x0135; // the pointed art's effect over its symbol: a little nearer the camera than the symbols (WHEEL_CAMERA_OFFSET)
            pub const WHEEL_SYMBOL_SKIP: i32 = 0x0136;
            pub const WHEEL_HOLD_RATE: i32 = 0x0137;
            pub const SHULK_EFFECT_SCALE: i32 = 0x0138; // the game's own effect size for each fighter (fighter_param's effect_scale), next to Shulk's, since the glows are made for his body
            pub const SPEED: i32 = 0x0139;
            pub const CRIT_POWER_MUL: i32 = 0x013A;
            pub const WITCH_BASE_MAX: i32 = 0x013B;
            pub const WITCH_BASE_MIN: i32 = 0x013C;
            pub const WITCH_PERCENT_FRAME: i32 = 0x013D;
            pub const WITCH_RECOVER: i32 = 0x013E;
            pub const WITCH_COST: i32 = 0x013F; // base_slow_frame_used_cost + base_slow_frame_success_cost: a hit is a use and a success at once
            pub const WITCH_INDIRECT_COST: i32 = 0x0140; // 0x1f3421e7d7, taken off for an indirect hit
            pub const WITCH_CLOCK_LENGTH: i32 = 0x0141;
            pub const RAND_STATS_MIN: i32 = 0x0142;
            pub const RAND_STATS_MAX: i32 = 0x0143;
        }
        pub mod instance {
            // flags
            pub const IS_LATE_PIVOT: i32 = 0x0007;
            pub const CAN_PERFECT_PIVOT: i32 = 0x0008;
            pub const IS_SMASH_TURN: i32 = 0x0009;
            pub const IS_GETTING_POSITION_FOR_ECB: i32 = 0x000D;
            // claude code: universal no special fall, "used this airtime" locks
            pub const SPECIAL_N_USED: i32 = 0x0010;
            pub const SPECIAL_S_USED: i32 = 0x0011;
            pub const SPECIAL_HI_USED: i32 = 0x0012;
            pub const SPECIAL_LW_USED: i32 = 0x0013;
            pub const IN_SPECIAL: i32 = 0x0014; // claude code: a special started on the ground (and its follow-up statuses) is running
            pub const SLIDE_OFF_AIR: i32 = 0x0015; // claude code: a ground move slid off and keeps going in the air
            pub const PARRY_SHIELD_HELD: i32 = 0x0016; // claude code: shield still held since a parry, so no startup parry yet
            pub const OFFSTAGE_METEOR: i32 = 0x007B; // claude code: launched by a weakened offstage meteor throw (general_statuses/grab.rs)
            pub const PLUNGE_EFFECT_SLEEP: i32 = 0x007A; // claude code: a plunge's effect script is asleep (general_statuses/slide_off.rs)
            pub const SLIDE_OFF_THROWN: i32 = 0x0017; // claude code: being thrown by a fighter who slid off an edge
            pub const CUSTOMS_PENDING: i32 = 0x0018; // claude code: Sm4sh customs not applied yet this match (src/config)
            pub const TETHER_WALL: i32 = 0x0019; // claude code: a tether is latched onto a wall (general_statuses/grab.rs)
            // claude code: aura mode (fighters/common/src/modes)
            pub const AURA_WEAPON_SCALED: i32 = 0x0030; // a weapon's size has had its Aura applied
            pub const AURA_IN_MOVE: i32 = 0x0031; // the current status is an attack or special, or follows on from one
            pub const AURA_ARTICLE_GROWN: i32 = 0x0032; // a pinned article has its fighter's Aura as its size (modes/aura.rs, size_article)
            pub const AURA_ARTICLE_MTX: i32 = 0x0033; // a pinned article's pin was switched to one that can be scaled (modes/aura.rs, size_article)
            // claude code: wall jump lock override (fighters/common/src/general_statuses/air.rs)
            pub const SPECIAL_N_AIR_USED: i32 = 0x0040; // started in the air since landing or the last wall jump
            pub const SPECIAL_S_AIR_USED: i32 = 0x0041;
            pub const SPECIAL_HI_AIR_USED: i32 = 0x0042;
            pub const SPECIAL_LW_AIR_USED: i32 = 0x0043;
            pub const SPECIAL_N_REFRESHED: i32 = 0x0044; // given back by a wall jump, whatever the fighter's own lock says
            pub const SPECIAL_S_REFRESHED: i32 = 0x0045;
            pub const SPECIAL_HI_REFRESHED: i32 = 0x0046;
            pub const SPECIAL_LW_REFRESHED: i32 = 0x0047;
            pub const SPECIALS_FORCED: i32 = 0x0048; // inside the air special check, refreshed specials let through
            // claude code: shield breaks (fighters/common/src/general_statuses/shield.rs)
            pub const SHIELD_CANCEL: i32 = 0x007C; // claude code: this GUARD_DAMAGE is a shield cancel, not a parry
            pub const SHIELD_CANCEL_BUFFERED: i32 = 0x007D; // claude code: shield pressed for a shield cancel or a burst, kept until it can come out
            pub const AIR_STUN: i32 = 0x007E; // claude code: a stun hit them in the air, which is a shield break launch (general_statuses/damage.rs)
            pub const AIR_BURY: i32 = 0x007F; // claude code: the last hit buries and got them in the air: the launch ends buried where it lands (general_statuses/damage.rs)
            pub const FREEZE_PENDING: i32 = 0x0072; // claude code: the hit being worked out freezes (general_statuses/damage.rs)
            pub const FROZEN: i32 = 0x006B; // claude code: frozen for this hitstun, no SDI/ASDI/DI/drift DI
            pub const SHIELD_BROKEN: i32 = 0x0050; // shield broke this stock, no shield until respawn
            pub const DOWN_STARTED: i32 = 0x0051; // claude code: this down's lying time is set (general_statuses/damage.rs)
            pub const THROW_PENDING: i32 = 0x0052; // claude code: a throw hit them; its numbers are in THROW_* (general_statuses/damage.rs)
            // claude code: monado arts mode (fighters/common/src/modes)
            pub const MONADO_MENU: i32 = 0x0060; // the mode's input started a pick and its buttons are all still held
            pub const MONADO_WHEEL: i32 = 0x0061; // the buttons held past circle_menu_frame, the stick picks
            pub const MONADO_ICON_SHOWN: i32 = 0x0062; // the HUD art icon is in (mode_all_in played)
            pub const MONADO_HUD_SET: i32 = 0x0063; // the HUD part is on and lifted for this fighter (first frame after a reset)
            // claude code: mode inputs (fighters/common/src/mode_inputs.rs)
            pub const INPUT_B_SPENT: i32 = 0x0064; // this B hold went to an up-B, it opens no mode until B is let go
            // Witch Time mode (fighters/common/src/modes)
            pub const WITCH_SLOWED: i32 = 0x0068; // slowed by the mode now
            // crit mode (fighters/common/src/modes), kept on the foe
            pub const CRIT_ROLLED: i32 = 0x0069; // the last hit rolled a crit
            pub const CRIT_PENDING: i32 = 0x006A; // a crit hit them, its zoom and sound are still to come
            // claude code: Second Jump Recovery (fighters/common/src/general_statuses/ground.rs)
            pub const SJR_JUMP_REFUND: i32 = 0x006E; // claude code: an SJR double jump is coming out; sjr_jump_refund gives its jump back
            // claude code: inescapable hits (fighters/common/src/general_statuses/damage.rs)
            pub const INESCAPABLE_HIT: i32 = 0x006D; // on the foe: the last hit was autolink or set knockback, no SDI/ASDI/DI/drift DI
            pub const NO_KNOCKBACK_STACK: i32 = 0x0077; // on the foe: the last hit, or the launch it landed on, was inescapable
            // claude code: platform cancel (fighters/common/src/opff.rs)
            pub const PLAT_CANCEL_BUFFERED: i32 = 0x006F; // down flick saved this rise: lands on the next soft platform the ECB's bottom reaches
            // claude code: held attack and special (fighters/common/src/function_hooks/requests.rs)
            pub const HOLD_REPEAT: i32 = 0x0078; // a held button counts as pressed again this frame
            pub const HOLD_REPEAT_READ: i32 = 0x0079; // a script was told so this frame
            pub const PLAT_CANCEL_LAND: i32 = 0x0070; // platform cancel landing this frame: any landing request becomes LANDING_LIGHT
            pub const IS_BACKDASH: i32 = 0x0071; // claude code: this DASH is a backdash: letting go on its first frame is a late pivot

            // claude code: float mode (fighters/common/src/modes)
            pub const FLOAT_ON: i32 = 0x0073; // floating now: gravity is off
            pub const FLOAT_USED: i32 = 0x0074; // this airtime's float is spent; landing gives it back
            pub const GRAB_GUESSED: i32 = 0x0076; // claude code: guessed the throw they're in, its hitstun starts their grab immunity (general_statuses/grab.rs)
            pub const RAND_STATS_KO: i32 = 0x0075; // claude code: rand_stats mode, this KO's stats are rolled already (fighters/common/src/modes)

            // ints
            pub const LEFT_STICK_FLICK_X: i32 = 0x0003;
            pub const LEFT_STICK_FLICK_Y: i32 = 0x0004;
            pub const RIGHT_STICK_FLICK_X: i32 = 0x0005;
            pub const RIGHT_STICK_FLICK_Y: i32 = 0x0006;
            pub const DOWN_FLICK_FRAME: i32 = 0x0016; // claude code: frames since the last unused grounded down flick (general_statuses/air.rs)
            pub const PARRY_FRAME: i32 = 0x00ED; // claude code: frames the successful parry has been out, 0 = none (general_statuses/shield.rs)
            pub const SHIELD_BURST_FRAME: i32 = 0x00EF; // claude code: frames until a burst can come out, counted outside hitlag
            pub const WALL_JUMP_LOCK: i32 = 0x00F0; // claude code: frames left of the wall jump lock after hitlag (general_statuses/air.rs)
            pub const HIT_HOLD_FRAME: i32 = 0x00F1; // claude code: frames left buried, stunned or asleep on the ground (general_statuses/damage.rs)
            pub const FREEZE_EFFECT: i32 = 0x00F4; // claude code: the freeze's ice effect handle (general_statuses/damage.rs)
            pub const PARRY_WINDOW_FRAME: i32 = 0x0008; // claude code: frames left in the open parry window
            pub const LAST_SPECIAL_KIND: i32 = 0x0007; // claude code: generic SPECIAL_* status last started, 0 = none
            pub const STATUS_REQUESTS_THIS_FRAME: i32 = 0x000B; // claude code: status requests so far this frame (crash guard, requests.rs)
            // claude code: held SDI (fighters/common/src/general_statuses/mod.rs)
            pub const SDI_COUNT: i32 = 0x000E; // SDI nudges so far this hitlag
            pub const SDI_WAIT: i32 = 0x000F; // frames until the next nudge
            pub const SHIELD_INNER_EFFECT: i32 = 0x0070; // claude code: the inner shield's effect handle, 0 = none (general_statuses/shield.rs)
            pub const AURA_EFFECT_L: i32 = 0x0010; // claude code: aura mode's left effect handle, 0 = none
            pub const AURA_EFFECT_R: i32 = 0x0011; // claude code: aura mode's right effect handle, 0 = none
            pub const BODY_MODEL: i32 = 0x0012; // claude code: aura and monado arts modes, what the fighter's model says (its place in modes/model.rs's BODY_MODELS, + 1), 0 = not looked up yet
            pub const HELD_JOINT: i32 = 0x0054; // claude code: aura mode, int64: the bones articles are pinned to (0x54..0x56)
            pub const HELD_FRAME: i32 = 0x0055; // claude code: frames each HELD_JOINT is still good for (0x55..0x57)
            pub const MONADO_RAISE_FRAME: i32 = 0x0058; // claude code: monado arts mode, frames in a row the HUD has covered a gauge (above 0), or had room nearer its own place (below 0)
            pub const GRAB_THROW_ATTACKER: i32 = 0x0059; // claude code: the throw the attacker last input in this grab (general_statuses/grab.rs)
            pub const DOWN_FRAME: i32 = 0x0013; // claude code: lying frames left before they can act (general_statuses/damage.rs)
            pub const SPECIAL_TURN_FRAME: i32 = 0x0015; // claude code: frames left for a motion input special's B-reverse (general_statuses/specials.rs)
            pub const SPECIAL_SPLIT_KIND: i32 = 0x0014; // claude code: own status a generic special handed over to on its first frame (ground/air split), 0 = none
            pub const STANCE_CUSTOM_N: i32 = 0x00B0; // claude code: Cloud, Joker and Sora: each special's custom number - 1, neutral to down (0xB0..0xB3)
            // claude code: monado arts mode (fighters/common/src/modes). arts are stored as index + 1
            // (jump 1, speed 2, shield 3, buster 4, smash 5), 0 = none
            pub const MONADO_ART: i32 = 0x0020; // the art active now
            pub const MONADO_ACTIVE_FRAME: i32 = 0x0021; // frames left of the active art
            pub const MONADO_COOLDOWN_JUMP: i32 = 0x0022; // frames left of each art's cooldown, jump to smash (0x22..0x26)
            pub const MONADO_MENU_FRAME: i32 = 0x0027; // frames the buttons have been held since the pick started
            pub const MONADO_SELECT: i32 = 0x0028; // the art the wheel points at
            pub const MONADO_LAST: i32 = 0x0029; // the last art picked (taps go on from it, the HUD's old icon)
            pub const HOLD_FRAME: i32 = 0x00EC; // claude code: frames attack or special has been held (function_hooks/requests.rs)
            pub const MONADO_BLADE: i32 = 0x00F2; // the weapon Buster's fire is on (a Blade of modes/model.rs, by address), 0 = none, on the hands
            pub const MONADO_BLADE_PAIR: i32 = 0x00F3; // the one in the other hand
            pub const MONADO_GLOW: i32 = 0x00E2; // the art glow's effect handle, 0 = none
            pub const MONADO_GLOW_PAIR: i32 = 0x00E3; // the one on the second bone (feet, hands)
            pub const MONADO_FLASH_TIER: i32 = 0x002B; // mode_flashing_0K playing on the HUD, K + 1, 0 = none
            pub const MONADO_WHEEL_FRAME: i32 = 0x002C; // frames the wheel has been open (its zoom-in)
            pub const MONADO_CENTER_EFFECT: i32 = 0x002D; // the wheel's centre effect handle, 0 = none
            pub const MONADO_SECTOR_EFFECT: i32 = 0x002E; // the pointed art's effect handle, 0 = none
            pub const MONADO_SYMBOL_JUMP: i32 = 0x002F; // each art's wheel symbol handle, jump to smash (0x2F..0x33), 0 = none
            pub const MONADO_SECTOR_FRAME: i32 = 0x0034; // frames since the pointed art's effect on top was spawned
            pub const MONADO_SYMBOL_FRAME_JUMP: i32 = 0x0035; // frames since each art's wheel symbol was spawned, jump to smash (0x35..0x39)
            pub const MONADO_PENDING: i32 = 0x003A; // the art a tap scrolled to, + 1, waiting out neutral_frame; 0 = none
            pub const MONADO_PENDING_FRAME: i32 = 0x003B; // frames left before the tapped art starts
            pub const MONADO_FINISH_EFFECT: i32 = 0x0041; // the art effect jumped to its ending last frame, back to time scale 1.0 this frame; 0 = none
            pub const MONADO_GAUGE_JUMP: i32 = 0x003C; // each art's cooldown gauge handle under its wheel symbol, jump to smash (0x3C..0x40), 0 = none
            // Witch Time mode (fighters/common/src/modes)
            pub const WITCH_ATTACKER: i32 = 0x0048; // object id of the fighter whose hit is pending
            pub const WITCH_FOE_SLOW: i32 = 0x0049; // a slowed foe's effect handles, 0 = none
            pub const WITCH_FOE_CLOCK: i32 = 0x004A;
            pub const WITCH_SOUND: i32 = 0x004B; // their loop sound's handle
            pub const WITCH_SELF_SLOW: i32 = 0x004C; // the attacker's effect handles, 0 = none
            pub const WITCH_SELF_CLOCK: i32 = 0x004D;
            pub const WITCH_SELF_FRAME: i32 = 0x004E; // frames left of the attacker's clock
            // crit mode (fighters/common/src/modes), kept on the foe
            pub const CRIT_ATTACKER: i32 = 0x004F; // object id of what hit them last
            pub const CRIT_OWNER: i32 = 0x0050; // object id of the fighter whose crit is pending
            pub const STEP_DASH_FRAME: i32 = 0x0052; // claude code: frames left to re-step after a walk; -1 = this walk is a step dash (general_statuses/ground.rs)
            pub const INESCAPABLE_IDS: i32 = 0x0051; // claude code: on the attacker, bit N = hitbox id N is inescapable (general_statuses/damage.rs)
            // claude code: mode inputs (fighters/common/src/mode_inputs.rs)
            pub const INPUT_OPEN: i32 = 0x0060; // 1 while the Monado Arts menu its input opened is up
            pub const INPUT_HISTORY_NEXT: i32 = 0x0061; // the INPUT_HISTORY slot the next frame goes in
            pub const INPUT_LEFT: i32 = 0x0062; // the buttons that opened a mode and are still down since (src/mode_input.rs bits)
            pub const INPUT_HELD: i32 = 0x0068; // frames the input's buttons have all been down
            pub const INPUT_HISTORY: i32 = 0x0080; // the stick's last 96 frames (0x80..0xDF), see stick_entry in src/mode_input.rs
            // claude code: float mode (fighters/common/src/modes)
            pub const FLOAT_FRAME: i32 = 0x00E0; // frames of float left
            pub const FLOAT_EFFECT: i32 = 0x00E1; // the float effect's handle, 0 = none

            // floats
            pub const ECB_BOTTOM_Y_OFFSET: i32 = 0x0006;
            pub const CURR_DASH_SPEED: i32 = 0x0007;
            pub const ECB_CENTER_Y_OFFSET: i32 = 0x0008;
            pub const SLIDE_OFF_SPEED_Y: i32 = 0x0009; // claude code: fall speed of a slid-off move, kept across its statuses
            pub const PLUNGE_HIP_START: i32 = 0x005A; // claude code: the hip's height over the fighter's position as the motion began (a flying throw: the fighter's own height)
            pub const PLUNGE_HIP_PEAK: i32 = 0x005B; // claude code: the highest the hip has been since
            pub const TETHER_WALL_X: i32 = 0x000A; // claude code: where a tether is latched (general_statuses/grab.rs)
            pub const TETHER_WALL_Y: i32 = 0x000B;
            pub const TETHER_WALL_LR: i32 = 0x000C; // claude code: the way to the wall
            pub const SHIELD_INNER_RATIO: i32 = 0x0041; // claude code: the inner shield's size next to the full outer one (general_statuses/shield.rs)
            // claude code: the last throw hit on them, for a grab slam's lying time (general_statuses/damage.rs)
            pub const THROW_DAMAGE: i32 = 0x000E;
            pub const THROW_KBG: i32 = 0x000F;
            pub const THROW_FKB: i32 = 0x0010;
            pub const THROW_BKB: i32 = 0x0011;
            pub const LAUNCH_SPEED_Y: i32 = 0x000D; // claude code: a launch's vertical speed (knockback + gravity) last airborne frame (general_statuses/damage.rs)
            // claude code: aura mode (fighters/common/src/modes)
            pub const AURA_POWER: i32 = 0x0030; // a fighter's Aura multiplier, or a weapon's (taken from its owner), 0 = not worked out yet
            pub const AURA_STOCK_MUL: i32 = 0x0031; // Stock Aura multiplier now (eases toward the target)
            pub const AURA_STOCK_TARGET: i32 = 0x0032; // Stock Aura multiplier the current stock standings call for
            pub const AURA_STOCK_STEP: i32 = 0x0033; // how far the Stock Aura multiplier moves per frame toward the target
            pub const AURA_SIZE_BASE: i32 = 0x003A; // Luma, Pikmin and Wario's bike: their size before Aura
            pub const AURA_SIZE_SET: i32 = 0x003B; // Luma, Pikmin and Wario's bike: the size Aura last gave them, 0 = none yet
            // monado arts mode (fighters/common/src/modes), in card units up from the HUD's own place
            pub const MONADO_RAISE: i32 = 0x003C; // how high the HUD is now
            pub const MONADO_RAISE_GOAL: i32 = 0x003D; // how high it's going
            // Witch Time mode (fighters/common/src/modes)
            pub const WITCH_PENALTY: i32 = 0x0038; // frames off this attacker's next Witch Time, wears off
            pub const WITCH_PENDING: i32 = 0x0039; // a caught hit's base slow frames, 0 = none
            pub const RAND_STATS_MUL: i32 = 0x0042; // claude code: rand_stats mode, each stat's multiplier in RAND_STATS order (0x42..0x59), 0 = none

        }
        pub mod status {
            // flags
            pub const DISABLE_ECB_SHIFT: i32 = 0x1001;
            pub const IS_DASH_TO_RUN_FRAME: i32 = 0x1002;
            pub const IS_AFTER_DASH_TO_RUN_FRAME: i32 = 0x1003;
            pub const EDGE_STOP_SLIPPED: i32 = 0x1013; // claude code: this status asked to stop at edges and got plain ground correction instead
            pub const SLID_OFF_OWN_STATUS: i32 = 0x1014; // claude code: it slid off and runs on in the air under slide-off physics (opff.rs)
            pub const AURA_STATUS_ATTACKED: i32 = 0x1015; // claude code: this fighter-specific status has had a hitbox out, so it's a move (modes/aura.rs)
            pub const BOUNCE_RELEASED: i32 = 0x1016; // claude code: this bounce's DI and ASDI are done (general_statuses/damage.rs)
            pub const GROUND_METEOR_REBOUND: i32 = 0x1012; // claude code: this grounded spike's rebound is set (general_statuses/damage.rs)
            pub const BOUNCE_AIRBORNE: i32 = 0x1017; // claude code: this floor bounce has left the floor again (general_statuses/damage.rs)

            pub const SPECIAL_FREE_FALL: i32 = 0x1018; // claude code: FALL stands in for the kinetic type this special asked for (general_statuses/specials.rs)
            pub const HOLD_REPEAT_OFF: i32 = 0x101B; // claude code: a held button's repeat asked this status to change, so it has no more (function_hooks/requests.rs)
            pub const SUPER_JUMP: i32 = 0x101A; // claude code: this JUMP is a super jump (general_statuses/air.rs)
            pub const TETHER_WALL_JUMP: i32 = 0x101C; // claude code: this wall jump came off a tether (general_statuses/air.rs)
            pub const SPECIAL_OWN_MOVEMENT: i32 = 0x1019; // claude code: this special moves the fighter itself, so no free fall

            // ints
            pub const SPECIAL_KINETIC: i32 = 0x1001; // claude code: the kinetic type a free falling special asked for

            // floats
            pub const INITIAL_KNOCKBACK_VEL_X: i32 = 0x1001;
            pub const INITIAL_KNOCKBACK_VEL_Y: i32 = 0x1002;
            // claude code: motion plunge (general_statuses/slide_off.rs)
            pub const PLUNGE_HIP_Y: i32 = 0x1021; // the same height last frame
            pub const PLUNGE_SPEED: i32 = 0x1022; // the fall speed the motion gave this move, 0 = none
            pub const PLUNGE_RATE: i32 = 0x1023; // the motion rate to give back on touching down, 0 = pose not held
            pub const PLUNGE_HELD_FRAMES: i32 = 0x1024; // frames the pose has been held, 0 = never
            pub const PLUNGE_DROP_FRAME: i32 = 0x1025; // the motion frame it last dropped on
            pub const THROW_RING_FRAME: i32 = 0x1026; // claude code: the motion frame a throw's ground slam ring came out on, plus 1. 0 = none yet (general_statuses/grab.rs)
            pub const THROW_RING_GAP: i32 = 0x1027; // claude code: how far the foe's hip was over the thrower's as that ring came out (general_statuses/grab.rs)
            pub const RAND_STATS_MUL: i32 = 0x1003; // claude code: rand_stats.refresh, each stat's multiplier this status (0x1003..0x101A), 0 = not read yet
        }
    }
    // claude code: Palutena's Sm4sh customs (fighters/palutena/src/status)
    pub mod palutena {
        // tuning numbers, loaded from TUNING_INTS and TUNING_FLOATS below when a fighter or article is made
        pub mod tuning {
            // ints
            pub const RISE_FRAMES: i32 = 0x0127;
            pub const TOSS_LATE: i32 = 0x0128; // Sm4sh lowers the toss box's knockback 2 frames in
            pub const BURST_CLEAR: i32 = 0x0129;
            pub const BURST_FRAMES: i32 = 0x012A;
            pub const BURST_LAST: i32 = 0x012B;
            pub const TRAIL_EVERY: i32 = 0x012C;
            pub const ANGELIC_MISSILE_START: i32 = 0x012D;
            pub const FLIGHT: i32 = 0x012E;
            pub const JUMP_GLIDE_START: i32 = 0x012F;
            pub const GLIDE: i32 = 0x0130; // from the launch: 150 frames, forward speed steered 0.35 to 2.5 by 0.08 a frame past stick 0.3; once she stops rising, gravity 0.01 to a 0.5 fall
            pub const AERIAL: i32 = 0x0131; // Sm4sh row 27 (18 frames): read as the first launch frame an aerial may cancel into
            pub const BUFF: i32 = 0x0132; // buff: 720 frames (row 19), counted from the pose's first frame, plus the 35-frame pose itself (SSBWiki measured 755)
            pub const SLOW: i32 = 0x0133;
            pub const LIGHTWEIGHT_COOLDOWN: i32 = 0x0134;
            pub const STAR_MOVING: i32 = 0x0135; // Sm4sh's twinkle loop during the buff (LightweightTwinkle): a star every few frames, closer together while she moves
            pub const STAR_STILL: i32 = 0x0136;
            pub const ROCKET_JUMP_START: i32 = 0x0137;
            pub const SPECIAL_N_START: i32 = 0x0138;
            pub const HOLD_MIN: i32 = 0x0139;
            pub const HOLD_MAX: i32 = 0x013A;
            pub const REHIT: i32 = 0x013B; // the light boxes' rehit, read by acmd/specials.rs game_specialn3
            pub const SUPER_SPEED_START: i32 = 0x013C;
            pub const TIMER: i32 = 0x013D;
            pub const SUPER_SPEED_COOLDOWN: i32 = 0x013E;
            pub const FULL_POWER: i32 = 0x013F;
            // floats
            pub const OFFSET_X: i32 = 0x0144;
            pub const OFFSET_Y: i32 = 0x0145;
            pub const RISE: i32 = 0x0146;
            pub const TRAIL_ALPHA: i32 = 0x0147;
            pub const SMOKE_ALPHA: i32 = 0x0148;
            pub const FLIGHT_RATE: i32 = 0x0149;
            pub const SPEED_X: i32 = 0x014A;
            pub const SPEED_Y: i32 = 0x014B;
            pub const FLIGHT_BRAKE: i32 = 0x014C;
            pub const FLIGHT_GRAVITY: i32 = 0x014D;
            pub const FLIGHT_FALL: i32 = 0x014E;
            pub const ANGELIC_MISSILE_END_MUL_X: i32 = 0x014F;
            pub const ANGELIC_MISSILE_END_MUL_Y: i32 = 0x0150;
            pub const END_AIR_BRAKE: i32 = 0x0151;
            pub const END_GROUND_BRAKE: i32 = 0x0152;
            pub const END_GRAVITY: i32 = 0x0153;
            pub const CELESTIAL_FIREWORK_START_MUL_X: i32 = 0x0154; // x0.7 across (row 46), x0.6 up and down (row 47), then +0.6 up in the air (row 48)
            pub const CELESTIAL_FIREWORK_START_MUL_Y: i32 = 0x0155;
            pub const START_ADD_Y: i32 = 0x0156;
            pub const JUMP_GLIDE_START_MUL_X: i32 = 0x0157; // Sm4sh startup: speed x0.6 / y0.7, then Warp's startup gravity 0.03 to 0.75 (rows 1-3, same in Ultimate)
            pub const JUMP_GLIDE_START_MUL_Y: i32 = 0x0158;
            pub const START_GRAVITY: i32 = 0x0159;
            pub const START_FALL: i32 = 0x015A;
            pub const LAUNCH_X: i32 = 0x015B;
            pub const LAUNCH_Y_GROUND: i32 = 0x015C;
            pub const LAUNCH_Y_AIR: i32 = 0x015D;
            pub const STICK: i32 = 0x015E;
            pub const ACCEL: i32 = 0x015F;
            pub const MIN_X: i32 = 0x0160;
            pub const MAX_X: i32 = 0x0161;
            pub const GLIDE_GRAVITY: i32 = 0x0162;
            pub const GLIDE_FALL: i32 = 0x0163;
            pub const JUMP_GLIDE_LANDING: i32 = 0x0164;
            pub const JUMP_GLIDE_FALL_X_MUL: i32 = 0x0165; // Sm4sh helpless air speed x0.8, Ultimate raised Warp's to x1.0: same ratio here
            pub const START_FRAME: i32 = 0x0166; // the anim frame Sm4sh's start effect plays on: the buff starts there
            pub const LIGHTWEIGHT_START_MUL_X: i32 = 0x0167; // startup: speed x0.8 both ways (rows 20, 21)
            pub const LIGHTWEIGHT_START_MUL_Y: i32 = 0x0168;
            pub const DAMAGE_MUL: i32 = 0x0169; // row 17; row 18 (knockback taken) is 1.0, so reaction is left alone
            pub const STAR_SPEED: i32 = 0x016A;
            pub const START_MUL_X_GROUND: i32 = 0x016B; // startup: ground speed x0.35; air fall speed x0.15 under gravity x0.2
            pub const START_MUL_Y_AIR: i32 = 0x016C;
            pub const START_GRAVITY_MUL: i32 = 0x016D;
            pub const FIRE_Y_GROUND: i32 = 0x016E;
            pub const FIRE_Y_AIR: i32 = 0x016F; // sheet row 34 (0.95) is the air launch as a share of the ground one: 3.3 x 0.95
            pub const ACCEL_MUL: i32 = 0x0170; // air control in flight: half the fighter's air acceleration, her usual top air speed
            pub const MAX_MUL: i32 = 0x0171;
            pub const ROCKET_JUMP_LANDING: i32 = 0x0172;
            pub const ROCKET_JUMP_FALL_X_MUL: i32 = 0x0173; // Sm4sh helpless air speed x0.8, Ultimate raised Warp's to x1.0: same ratio here
            pub const FLICK_STICK: i32 = 0x0174; // the stick past this, the way she faces, is a flick
            pub const GROUND_ACCEL: i32 = 0x0175;
            pub const GROUND_MAX: i32 = 0x0176;
            pub const AIR_MIN: i32 = 0x0177;
            pub const AIR_ACCEL: i32 = 0x0178;
            pub const AIR_MAX: i32 = 0x0179;
            pub const AIR_SPEED_Y: i32 = 0x017A;
            pub const AIR_GRAVITY: i32 = 0x017B;
            pub const AIR_FALL: i32 = 0x017C;
            pub const SUPER_SPEED_END_MUL_X: i32 = 0x017D;
            pub const SUPER_SPEED_END_MUL_Y: i32 = 0x017E;
            pub const ARMOR: i32 = 0x017F;
        }
        pub mod instance {
            // flags
            pub const HEAVENLY_LIGHT_COLUMN: i32 = 0x0100; // the looping light column is out
            pub const JUMP_GLIDE_HELPLESS: i32 = 0x0101; // an aerial cancelled the glide: it ends in helpless fall
            pub const REFLECT_BARRIER_MAKING: i32 = 0x0102; // the board is being made now, its id isn't known yet

            // ints
            pub const REFLECT_BARRIER_BOARD: i32 = 0x0100; // the board's object id, 0 = none
            pub const SUPER_SPEED_COOLDOWN: i32 = 0x0101; // frames before the next run
            pub const LIGHTWEIGHT_BUFF: i32 = 0x0102; // frames left of the buff
            pub const LIGHTWEIGHT_SLOW: i32 = 0x0103; // frames left of the slowdown after it
            pub const LIGHTWEIGHT_COOLDOWN: i32 = 0x0104; // frames left of the wait after that

            // floats
            pub const SUPER_SPEED_CARRY: i32 = 0x0100; // the run's speed, kept for the jump out of it
        }
        pub mod status {
            // flags
            pub const JUMP_GLIDE_FALLING: i32 = 0x1100; // done rising, glide gravity is on
            pub const LIGHTWEIGHT_STARTED: i32 = 0x1101; // this pose has started its buff

            // ints, shared: only one special runs at a time
            pub const SPECIAL_PHASE: i32 = 0x1100; // the move's PHASE_* now
            pub const SPECIAL_FRAME: i32 = 0x1101; // frames since the phase started

            // floats
            pub const SPECIAL_SPEED: i32 = 0x1100; // the move's own forward speed
        }
    }
    pub mod pikachu {
        pub mod instance {
            pub const JOLT_X: i32 = 0x0100; // Thunder Wave: where the ground jolt's ball was last frame
            pub const JOLT_Y: i32 = 0x0101;
        }
    }
    pub mod kirby {
        pub mod status {
            pub const STONE_HOP: i32 = 0x1100; // Meteor Stone: on while it lifts Kirby off the ground
        }
    }
    pub mod rockman {
        // tuning numbers, loaded from TUNING_INTS and TUNING_FLOATS below when a fighter or article is made
        pub mod tuning {
            // ints
            pub const BOMB_LIFE: i32 = 0x0141;
            pub const BLADE_LIFE: i32 = 0x0142;
            pub const BLADE_TURN_BACK: i32 = 0x0143;
            pub const ICE_LIFE: i32 = 0x0144;
            pub const BURST_FRAMES: i32 = 0x0145;
            // floats
            pub const BOMB_SPEED: i32 = 0x0180;
            pub const BOMB_TOSS: i32 = 0x0181;
            pub const BOMB_GRAVITY: i32 = 0x0182;
            pub const BOMB_SPEED_Y_MAX: i32 = 0x0183;
            pub const BOMB_SPIN: i32 = 0x0184;
            pub const BLADE_SPEED: i32 = 0x0185;
            pub const BLADE_SPIN: i32 = 0x0186;
            pub const ICE_SPEED: i32 = 0x0187;
            pub const ICE_OFFSET_X: i32 = 0x0188;
            pub const ICE_OFFSET_Y: i32 = 0x0189;
        }
        pub mod instance {
            pub const SKULL_REFLECTOR: i32 = 0x0100; // Skull Barrier: on while its skulls reflect
        }
        pub mod status {
            pub const BLADE_THROWN: i32 = 0x1100; // Hyper Bomb, Shadow Blade: on once it leaves his hand
        }
    }
    pub mod sonic {
        pub mod instance {
            pub const SPRINGS_USED: i32 = 0x0100; // Double Spring: up specials since the ground or a hit
        }
    }
    pub mod purin {
        // tuning numbers, loaded from TUNING_INTS and TUNING_FLOATS below when a fighter or article is made
        pub mod tuning {
            // ints
            pub const REHIT: i32 = 0x0140;
        }
    }
    pub mod wiifit {
        // tuning numbers, loaded from TUNING_INTS and TUNING_FLOATS below when a fighter or article is made
        pub mod tuning {
            // floats
            pub const FULL: i32 = 0x018A;
        }
    }
}

pub mod statuses {}

pub mod articles {}

// every tuning number and its value. VarModule::new loads them, so they are set before anything can read them
pub const TUNING_INTS: &[(i32, i32)] = &[
    (vars::common::tuning::MAX_REQUESTS_PER_FRAME, 32),
    (vars::common::tuning::REPEAT_FRAME, 3),
    (vars::common::tuning::WALL_JUMP_LOCK_FRAMES, 3),
    (vars::common::tuning::WALL_JUMP_MAX, 1),
    (vars::common::tuning::GUESS_FRAMES, 3),
    (vars::common::tuning::PARRY_HITLAG, 3),
    (vars::common::tuning::BURST_START, 3),
    (vars::common::tuning::HOLD_FRAMES, 60),
    (vars::common::tuning::EARLY_BUTTON_FRAME, 3),
    (vars::common::tuning::UNDO_MOVE_FRAME, 3),
    (vars::common::tuning::FLOAT_FRAMES, 150),
    (vars::common::tuning::CIRCLE_MENU_FRAME, 10),
    (vars::common::tuning::WHEEL_ZOOM_FRAME, 8),
    (vars::common::tuning::WHEEL_HOLD_FRAME, 44),
    (vars::common::tuning::WHEEL_FINISH_FRAME, 45),
    (vars::common::tuning::WHEEL_IMPOSSIBLE_HOLD_FRAME, 10),
    (vars::common::tuning::TAP_WAIT_FRAME, 30),
    (vars::common::tuning::COVERED_FRAMES, 15),
    (vars::common::tuning::NEARER_FRAMES, 60),
    (vars::common::tuning::CRIT_RATE, 8),
    (vars::common::tuning::WITCH_SLOW_RATE, 8),
    (vars::common::tuning::WITCH_FRAME_MAX, 240),
    (vars::common::tuning::WITCH_SELF_FRAME, 30),
    (vars::palutena::tuning::RISE_FRAMES, 27),
    (vars::palutena::tuning::TOSS_LATE, 2),
    (vars::palutena::tuning::BURST_CLEAR, 16),
    (vars::palutena::tuning::BURST_FRAMES, 20),
    (vars::palutena::tuning::BURST_LAST, 16),
    (vars::palutena::tuning::TRAIL_EVERY, 3),
    (vars::palutena::tuning::ANGELIC_MISSILE_START, 27),
    (vars::palutena::tuning::FLIGHT, 26),
    (vars::palutena::tuning::JUMP_GLIDE_START, 16),
    (vars::palutena::tuning::GLIDE, 150),
    (vars::palutena::tuning::AERIAL, 18),
    (vars::palutena::tuning::BUFF, 720 + 35),
    (vars::palutena::tuning::SLOW, 300),
    (vars::palutena::tuning::LIGHTWEIGHT_COOLDOWN, 300),
    (vars::palutena::tuning::STAR_MOVING, 4),
    (vars::palutena::tuning::STAR_STILL, 16),
    (vars::palutena::tuning::ROCKET_JUMP_START, 11),
    (vars::palutena::tuning::SPECIAL_N_START, 20),
    (vars::palutena::tuning::HOLD_MIN, 18),
    (vars::palutena::tuning::HOLD_MAX, 180),
    (vars::palutena::tuning::REHIT, 5),
    (vars::palutena::tuning::SUPER_SPEED_START, 11),
    (vars::palutena::tuning::TIMER, 60),
    (vars::palutena::tuning::SUPER_SPEED_COOLDOWN, 230),
    (vars::palutena::tuning::FULL_POWER, 42),
    (vars::purin::tuning::REHIT, 3),
    (vars::rockman::tuning::BOMB_LIFE, 90),
    (vars::rockman::tuning::BLADE_LIFE, 53),
    (vars::rockman::tuning::BLADE_TURN_BACK, 25),
    (vars::rockman::tuning::ICE_LIFE, 34),
    (vars::rockman::tuning::BURST_FRAMES, 20)
];

pub const TUNING_FLOATS: &[(i32, f32)] = &[
    (vars::common::tuning::SUPER_JUMP_MUL, 1.75),
    (vars::common::tuning::LAG_FRAME, 60.0),
    (vars::common::tuning::WALL_REACH, 8.0),
    (vars::common::tuning::GUESS_STICK, 0.5),
    (vars::common::tuning::RING_FRAMES, 12.0),
    (vars::common::tuning::SLAM_HIP_GAP, 8.0),
    (vars::common::tuning::OFFSTAGE_METEOR_DIV, 3.0),
    (vars::common::tuning::WALL_ANGLE_MAX, 45.0),
    (vars::common::tuning::PLUNGE_RISE_MIN, 3.0),
    (vars::common::tuning::PLUNGE_HIT_WAIT, 3.0),
    (vars::common::tuning::PLUNGE_LANDED_HEIGHT, 2.0),
    (vars::common::tuning::PLUNGE_SPEED_MAX, 12.0),
    (vars::common::tuning::MIN_AURAPOWER, 0.66),
    (vars::common::tuning::MAX_AURAPOWER, 1.67),
    (vars::common::tuning::BASIS_DAMAGE, 65.0),
    (vars::common::tuning::MAX_DAMAGE, 190.0),
    (vars::common::tuning::HANDI_MAX, 0.66),
    (vars::common::tuning::HANDI_MIN, 1.8),
    (vars::common::tuning::BOTTOM, 0.6),
    (vars::common::tuning::CAP, 1.8),
    (vars::common::tuning::STOCK_EASE_FRAMES, 375.0),
    (vars::common::tuning::MIN_SCALE, 0.4),
    (vars::common::tuning::MIN_SCALE_AURA, 0.6),
    (vars::common::tuning::MAX_SCALE, 1.2),
    (vars::common::tuning::MAX_SCALE_AURA, 1.35),
    (vars::common::tuning::GRIP_REACH, 3.0),
    (vars::common::tuning::FLOAT_GROUND_REACH, 6.0),
    (vars::common::tuning::FLOAT_GROUND_Y, 1.5),
    (vars::common::tuning::CIRCLE_MENU_STICK_VALUE, 0.6),
    (vars::common::tuning::SHIELD_ENDURE_MUL, 2.0),
    (vars::common::tuning::SHIELD_ENDURE_REGEN_MUL, 2.0),
    (vars::common::tuning::SPECIAL_HI_HEIGHT_MUL, 1.5),
    (vars::common::tuning::WHEEL_CAMERA_OFFSET, 20.0),
    (vars::common::tuning::WHEEL_ALPHA_OTHER, 0.8),
    (vars::common::tuning::WHEEL_ALPHA_IMPOSSIBLE, 0.55),
    (vars::common::tuning::WHEEL_HEIGHT, 13.0),
    (vars::common::tuning::WHEEL_TOP_CAMERA_OFFSET, -3.0),
    (vars::common::tuning::WHEEL_POINTED_CAMERA_OFFSET, 22.0),
    (vars::common::tuning::WHEEL_SYMBOL_SKIP, 44.0),
    (vars::common::tuning::WHEEL_HOLD_RATE, 0.00001),
    (vars::common::tuning::SHULK_EFFECT_SCALE, 1.05),
    (vars::common::tuning::SPEED, 4.0),
    (vars::common::tuning::CRIT_POWER_MUL, 2.0),
    (vars::common::tuning::WITCH_BASE_MAX, 90.0),
    (vars::common::tuning::WITCH_BASE_MIN, 22.0),
    (vars::common::tuning::WITCH_PERCENT_FRAME, 0.3),
    (vars::common::tuning::WITCH_RECOVER, 0.04),
    (vars::common::tuning::WITCH_COST, 60.0 + 40.0),
    (vars::common::tuning::WITCH_INDIRECT_COST, 30.0),
    (vars::common::tuning::WITCH_CLOCK_LENGTH, 60.0),
    (vars::common::tuning::RAND_STATS_MIN, 0.5),
    (vars::common::tuning::RAND_STATS_MAX, 2.0),
    (vars::palutena::tuning::OFFSET_X, 12.0),
    (vars::palutena::tuning::OFFSET_Y, 5.0),
    (vars::palutena::tuning::RISE, 1.5),
    (vars::palutena::tuning::TRAIL_ALPHA, 0.5),
    (vars::palutena::tuning::SMOKE_ALPHA, 0.4),
    (vars::palutena::tuning::FLIGHT_RATE, 1.0 / 0.7),
    (vars::palutena::tuning::SPEED_X, 2.6),
    (vars::palutena::tuning::SPEED_Y, 0.6),
    (vars::palutena::tuning::FLIGHT_BRAKE, 0.02),
    (vars::palutena::tuning::FLIGHT_GRAVITY, 0.024),
    (vars::palutena::tuning::FLIGHT_FALL, 1.1),
    (vars::palutena::tuning::ANGELIC_MISSILE_END_MUL_X, 0.7),
    (vars::palutena::tuning::ANGELIC_MISSILE_END_MUL_Y, 0.8),
    (vars::palutena::tuning::END_AIR_BRAKE, 0.02),
    (vars::palutena::tuning::END_GROUND_BRAKE, 0.09),
    (vars::palutena::tuning::END_GRAVITY, 0.04),
    (vars::palutena::tuning::CELESTIAL_FIREWORK_START_MUL_X, 0.7),
    (vars::palutena::tuning::CELESTIAL_FIREWORK_START_MUL_Y, 0.6),
    (vars::palutena::tuning::START_ADD_Y, 0.6),
    (vars::palutena::tuning::JUMP_GLIDE_START_MUL_X, 0.6),
    (vars::palutena::tuning::JUMP_GLIDE_START_MUL_Y, 0.7),
    (vars::palutena::tuning::START_GRAVITY, 0.03),
    (vars::palutena::tuning::START_FALL, 0.75),
    (vars::palutena::tuning::LAUNCH_X, 0.8),
    (vars::palutena::tuning::LAUNCH_Y_GROUND, 1.8),
    (vars::palutena::tuning::LAUNCH_Y_AIR, 3.5),
    (vars::palutena::tuning::STICK, 0.3),
    (vars::palutena::tuning::ACCEL, 0.08),
    (vars::palutena::tuning::MIN_X, 0.35),
    (vars::palutena::tuning::MAX_X, 2.5),
    (vars::palutena::tuning::GLIDE_GRAVITY, 0.01),
    (vars::palutena::tuning::GLIDE_FALL, 0.5),
    (vars::palutena::tuning::JUMP_GLIDE_LANDING, 30.0),
    (vars::palutena::tuning::JUMP_GLIDE_FALL_X_MUL, 1.0),
    (vars::palutena::tuning::START_FRAME, 2.0),
    (vars::palutena::tuning::LIGHTWEIGHT_START_MUL_X, 0.8),
    (vars::palutena::tuning::LIGHTWEIGHT_START_MUL_Y, 0.8),
    (vars::palutena::tuning::DAMAGE_MUL, 1.1),
    (vars::palutena::tuning::STAR_SPEED, 0.3),
    (vars::palutena::tuning::START_MUL_X_GROUND, 0.35),
    (vars::palutena::tuning::START_MUL_Y_AIR, 0.15),
    (vars::palutena::tuning::START_GRAVITY_MUL, 0.2),
    (vars::palutena::tuning::FIRE_Y_GROUND, 3.3),
    (vars::palutena::tuning::FIRE_Y_AIR, 3.135),
    (vars::palutena::tuning::ACCEL_MUL, 0.5),
    (vars::palutena::tuning::MAX_MUL, 1.0),
    (vars::palutena::tuning::ROCKET_JUMP_LANDING, 38.0),
    (vars::palutena::tuning::ROCKET_JUMP_FALL_X_MUL, 1.0),
    (vars::palutena::tuning::FLICK_STICK, 0.8),
    (vars::palutena::tuning::GROUND_ACCEL, 0.14),
    (vars::palutena::tuning::GROUND_MAX, 3.2),
    (vars::palutena::tuning::AIR_MIN, 0.5),
    (vars::palutena::tuning::AIR_ACCEL, 0.12),
    (vars::palutena::tuning::AIR_MAX, 3.8),
    (vars::palutena::tuning::AIR_SPEED_Y, 0.15),
    (vars::palutena::tuning::AIR_GRAVITY, 0.15),
    (vars::palutena::tuning::AIR_FALL, 2.2),
    (vars::palutena::tuning::SUPER_SPEED_END_MUL_X, 0.5),
    (vars::palutena::tuning::SUPER_SPEED_END_MUL_Y, 0.2),
    (vars::palutena::tuning::ARMOR, 20.0),
    (vars::rockman::tuning::BOMB_SPEED, 1.3),
    (vars::rockman::tuning::BOMB_TOSS, 2.8),
    (vars::rockman::tuning::BOMB_GRAVITY, 0.13),
    (vars::rockman::tuning::BOMB_SPEED_Y_MAX, 4.0),
    (vars::rockman::tuning::BOMB_SPIN, 12.0),
    (vars::rockman::tuning::BLADE_SPEED, 2.1),
    (vars::rockman::tuning::BLADE_SPIN, 40.0),
    (vars::rockman::tuning::ICE_SPEED, 2.04),
    (vars::rockman::tuning::ICE_OFFSET_X, 10.0),
    (vars::rockman::tuning::ICE_OFFSET_Y, 7.3),
    (vars::wiifit::tuning::FULL, 0.95)
];
