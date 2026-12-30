//! This entire file might get deleted at some point, might do
//! something different.

#![allow(dead_code)]

use modular_bitfield::{
    bitfield,
    specifiers::{B1, B2, B3, B8},
};

#[bitfield]
pub(crate) struct FixedDataSection {
    // Config A
    pub(crate) num_short_timers: B2,
    pub(crate) num_long_timers: B2,
    pub(crate) num_masks: B2,
    pub(crate) num_threshes: B2,

    // Config B
    #[skip(setters)]
    pub(crate) jump: B1,
    #[skip]
    _unused: B1,
    #[skip(setters)]
    pub(crate) is_stopped: B1,
    #[skip]
    _zero: B1,
    pub(crate) do_previous_axis_sign: bool,
    pub(crate) do_integrate_angles: bool,
    pub(crate) do_extended_sinmux: bool,
    pub(crate) do_decimation: bool,

    // Size
    pub(crate) program_size: B8,

    #[skip(setters)]
    pub(crate) input_select: B3,
    #[skip(setters)]
    pub(crate) do_use_thresh_3: B1,
    #[skip(setters)]
    pub(crate) do_reset_tam_on_next: B1,
    #[skip(setters)]
    pub(crate) is_signed: B1,
    #[skip(setters)]
    pub(crate) mask_sel: B2,

    #[skip(setters)]
    pub reset_pointer: B8,

    #[skip(setters)]
    pub program_pointer: B8,
}
