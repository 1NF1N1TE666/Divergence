// hdr: HDR's VarModule (utils/src/modules/var.rs), the per-object variable storage. unchanged but
// for the export names (below)
use smash::app::BattleObject;

use super::VAR_MODULE_OFFSET;

macro_rules! get_var_module {
    ($object:ident) => {{
        unsafe {
            let vtable = *($object as *mut *mut *mut u64);
            &mut *super::get_entry::<VarModule>(vtable, VAR_MODULE_OFFSET).expect("Did not find VarModule!")
        }
    }}
}

macro_rules! has_var_module {
    ($object:ident) => {{
        unsafe {
            if $object.is_null() {
                false
            } else {
                let vtable = *($object as *mut *mut *mut u64);
                super::is_hdr_object(vtable as _) && !super::get_entry::<VarModule>(vtable, VAR_MODULE_OFFSET).is_none()
            }
        }
    }}
}

macro_rules! require_var_module {
    ($object:ident) => {{
        if !has_var_module!($object) {
            panic!("BattleObject does not contain reference to VarModule!");
        }
        get_var_module!($object)
    }}
}

#[repr(C)]
pub struct VarModule {
    int: [Vec<i32>; 2],
    int64: [Vec<u64>; 2],
    float: [Vec<f32>; 2],
    flag: [Vec<bool>; 2]
}

/// An additional module to be used with Smash's `BattleObject` class. This handles storing and retrieving primitive variables
/// that you want to associate with a specific object (such as associating a gimmick timer with mario or dk)
// claude code: every export below carries a Divergence prefix. exported names are global across plugins:
// Alucard's moveset plugin (richter c120-c127) exports its own HDR-style VarModule under the plain
// VarModule__* names, loads first, and Divergence's own calls were bound to it. it doesn't know
// Divergence's storage, so every write was lost and every read came back 0 / false, for every fighter
// (found through the slide-off fall: SLIDE_OFF_AIR never stayed on). same lesson as the
// get_param hooks in function_hooks/get_param.rs
impl VarModule {
    /// Resets all integers that are within the instance array.
    pub const RESET_INSTANCE_INT:   u8 = 0b00000001;
    /// Resets all 64-bit values that are within the instance array
    pub const RESET_INSTANCE_INT64: u8 = 0b00000010;
    /// Resets all floats that are within the instance array
    pub const RESET_INSTANCE_FLOAT: u8 = 0b00000100;
    /// Resets all flags that are within the instance array (default is `false`)
    pub const RESET_INSTANCE_FLAG:  u8 = 0b00001000;

    /// Resets all integers that are within the status array
    pub const RESET_STATUS_INT:   u8 = 0b00010000;
    /// Resets all 64-bit values that are within the status array
    pub const RESET_STATUS_INT64: u8 = 0b00100000;
    /// Resets all floats that are within the status array
    pub const RESET_STATUS_FLOAT: u8 = 0b01000000;
    /// Resets all flags that are within the status array
    pub const RESET_STATUS_FLAG:  u8 = 0b10000000;

    /// Constructs a new instance of `VarModule` that defaults all values to either `0` or `false`
    /// # Returns
    /// A blank `VarModule` instance
    pub(crate) fn new() -> Self {
        let mut module = Self {
            int: [vec![0; 0x200], vec![0; 0x200]],
            int64: [vec![0; 0x200], vec![0; 0x200]],
            float: [vec![0.0; 0x200], vec![0.0; 0x200]],
            flag: [vec![false; 0x200], vec![false; 0x200]]
        };
        module.load_tuning();
        module
    }

    // claude code: Divergence's tuning numbers (consts.rs TUNING_INTS, TUNING_FLOATS), in every new module and after an instance reset
    fn load_tuning(&mut self) {
        for (id, value) in crate::consts::TUNING_INTS {
            self.int[0][*id as usize] = *value;
        }
        for (id, value) in crate::consts::TUNING_FLOATS {
            self.float[0][*id as usize] = *value;
        }
    }

    /// Checks if the object has `VarModule`
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    #[export_name = "DivergenceVarModule__has_var_module"]
    pub extern "Rust" fn has_var_module(object: *mut BattleObject) -> bool {
        has_var_module!(object)
    }

    /// Resets various `VarModule` arrays depending on the mask
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `mask` - A mask of the reset values to determine what to reset
    #[export_name = "DivergenceVarModule__reset"]
    pub extern "Rust" fn reset(object: *mut BattleObject, mask: u8) {
        let module = require_var_module!(object);
        if mask & Self::RESET_INSTANCE_INT != 0 {
            module.int[0].fill(0);
        }
        if mask & Self::RESET_STATUS_INT != 0 {
            module.int[1].fill(0);
        }
        if mask & Self::RESET_INSTANCE_INT64 != 0 {
            module.int64[0].fill(0);
        }
        if mask & Self::RESET_STATUS_INT64 != 0 {
            module.int64[1].fill(0);
        }
        if mask & Self::RESET_INSTANCE_FLOAT != 0 {
            module.float[0].fill(0.0);
        }
        if mask & Self::RESET_STATUS_FLOAT != 0 {
            module.float[1].fill(0.0);
        }
        if mask & Self::RESET_INSTANCE_FLAG != 0 {
            module.flag[0].fill(false);
        }
        if mask & Self::RESET_STATUS_FLAG != 0 {
            module.flag[1].fill(false);
        }
        if mask & (Self::RESET_INSTANCE_INT | Self::RESET_INSTANCE_FLOAT) != 0 {
            module.load_tuning();
        }
    }

    /// Retrieves an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to retrieve
    /// # Returns
    /// The variable requested
    #[export_name = "DivergenceVarModule__get_int"]
    pub extern "Rust" fn get_int(object: *mut BattleObject, what: i32) -> i32 {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int[vec_index][index]
    }

    /// Retrieves a float
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to retrieve
    /// # Returns
    /// The variable requested
    #[export_name = "DivergenceVarModule__get_float"]
    pub extern "Rust" fn get_float(object: *mut BattleObject, what: i32) -> f32 {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.float[vec_index][index]
    }

    /// Retrieves a 64-bit value
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to retrieve
    /// # Returns
    /// The variable requested
    #[export_name = "DivergenceVarModule__get_int64"]
    pub extern "Rust" fn get_int64(object: *mut BattleObject, what: i32) -> u64 {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int64[vec_index][index]
    }

    /// Retrieves a flag
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to retrieve
    /// # Returns
    /// The variable requested
    #[export_name = "DivergenceVarModule__is_flag"]
    pub extern "Rust" fn is_flag(object: *mut BattleObject, what: i32) -> bool {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.flag[vec_index][index]
    }

    /// Sets an integer value
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// * `val` - The value to set the variable to
    #[export_name = "DivergenceVarModule__set_int"]
    pub extern "Rust" fn set_int(object: *mut BattleObject, what: i32, val: i32) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int[vec_index][index] = val;
    }

    /// Sets a float value
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// * `val` - The value to set the variable to
    #[export_name = "DivergenceVarModule__set_float"]
    pub extern "Rust" fn set_float(object: *mut BattleObject, what: i32, val: f32) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.float[vec_index][index] = val;
    }

    /// Sets a 64-bit value
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// * `val` - The value to set the variable to
    #[export_name = "DivergenceVarModule__set_int64"]
    pub extern "Rust" fn set_int64(object: *mut BattleObject, what: i32, val: u64) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int64[vec_index][index] = val;
    }

    /// Sets a flag
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// * `val` - The value to set the variable to
    #[export_name = "DivergenceVarModule__set_flag"]
    pub extern "Rust" fn set_flag(object: *mut BattleObject, what: i32, val: bool) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.flag[vec_index][index] = val;
    }

    /// Sets a flag to false
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// # Note
    /// This method is equivalent to `VarModule::set_flag(object, what, false)`
    #[export_name = "DivergenceVarModule__off_flag"]
    pub extern "Rust" fn off_flag(object: *mut BattleObject, what: i32) {
        Self::set_flag(object, what, false);
    }

    /// Sets a flag to true
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to set
    /// # Note
    /// This method is equivalent to `VarModule::set_flag(object, what, true)`
    #[export_name = "DivergenceVarModule__on_flag"]
    pub extern "Rust" fn on_flag(object: *mut BattleObject, what: i32) {
        Self::set_flag(object, what, true);
    }

    /// Countdowns an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to count down
    /// * `min` - The minimum value that variable should be before we are done counting down
    /// # Returns
    /// * `true` - `what` was less than `min` before or after decrementing
    /// * `false` - `what` remains greater than or equal to `min` after decrementing
    #[export_name = "DivergenceVarModule__countdown_int"]
    pub extern "Rust" fn countdown_int(object: *mut BattleObject, what: i32, min: i32) -> bool {
        if Self::get_int(object, what) > min {
            Self::dec_int(object, what);
            Self::get_int(object, what) == min
        } else {
            false
        }
    }

    /// Adds a value to an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to add to
    /// * `amount` - The value to add to the variable
    #[export_name = "DivergenceVarModule__add_int"]
    pub extern "Rust" fn add_int(object: *mut BattleObject, what: i32, amount: i32) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int[vec_index][index] += amount;
    }

    /// Subtracts a value from an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to subtract from
    /// * `amount` - The value to subtract from the variable
    #[export_name = "DivergenceVarModule__sub_int"]
    pub extern "Rust" fn sub_int(object: *mut BattleObject, what: i32, amount: i32) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.int[vec_index][index] -= amount;
    }

    /// Increments an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to increment
    /// # Note
    /// This is functionally equivalent to `VarModule::add_int(object, what, 1)`
    #[export_name = "DivergenceVarModule__inc_int"]
    pub extern "Rust" fn inc_int(object: *mut BattleObject, what: i32) {
        Self::add_int(object, what, 1);
    }

    /// Decrements an integer
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to decrement
    /// # Note
    /// This is functionally equivalent to `VarModule::sub_int(object, what, 1)`
    #[export_name = "DivergenceVarModule__dec_int"]
    pub extern "Rust" fn dec_int(object: *mut BattleObject, what: i32) {
        Self::sub_int(object, what, 1);
    }

    /// Adds a value to float
    /// # Arguments
    /// * `object` - The owning `BattleObject` instance
    /// * `what` - The variable to add on to
    /// * `amount` - The amount to add to the variable
    #[export_name = "DivergenceVarModule__add_float"]
    pub extern "Rust" fn add_float(object: *mut BattleObject, what: i32, amount: f32) {
        let module = require_var_module!(object);
        let vec_index = ((what >> 0xC) & 0x1) as usize;
        let index = (what & 0xFFF) as usize;
        module.float[vec_index][index] += amount;
    }

}
