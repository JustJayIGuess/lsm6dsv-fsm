//! This entire file might get deleted at some point, might do
//! something different.

use modular_bitfield::{
    bitfield,
    specifiers::{B1, B2, B3, B8},
};

#[bitfield]
pub struct FixedDataSection {
    // Config A
    pub num_short_timers: B2,
    pub num_long_timers: B2,
    pub num_masks: B2,
    pub num_threshes: B2,

    // Config B
    #[skip(setters)]
    pub jump: B1,
    #[skip]
    _unused: B1,
    #[skip(setters)]
    pub is_stopped: B1,
    #[skip]
    _zero: B1,
    pub do_previous_axis_sign: bool,
    pub do_integrate_angles: bool,
    pub do_extended_sinmux: bool,
    pub do_decimation: bool,

    // Size
    pub program_size: B8,

    #[skip(setters)]
    pub input_select: B3,
    #[skip(setters)]
    pub do_use_thresh_3: B1,
    #[skip(setters)]
    pub do_reset_tam_on_next: B1,
    #[skip(setters)]
    pub is_signed: B1,
    #[skip(setters)]
    pub mask_sel: B2,

    #[skip(setters)]
    pub reset_pointer: B8,

    #[skip(setters)]
    pub program_pointer: B8,
}
