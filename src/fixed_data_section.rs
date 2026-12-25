//! This entire file might get deleted at some point, might do
//! something different.

use modular_bitfield::{
    bitfield,
    specifiers::{B1, B2, B3, B8},
};

// macro_rules! two_bit_num {
//     ($name:ident) => {
//         pub enum $name {
//             None,
//             One,
//             Two,
//             Three,
//         }

//         impl $name {
//             pub fn n(&self) -> usize {
//                 match self {
//                     Self::None => 0,
//                     Self::One => 1,
//                     Self::Two => 2,
//                     Self::Three => 3,
//                 }
//             }
//         }
//     };
// }

// macro_rules! two_bit_num {
//     ($name:ident) => {
//         pub enum $name {
//             None,
//             One,
//             Two,
//             Three,
//         }

//         impl $name {
//             pub fn n(&self) -> usize {
//                 match self {
//                     Self::None => 0,
//                     Self::One => 1,
//                     Self::Two => 2,
//                     Self::Three => 3,
//                 }
//             }
//         }
//     };
// }

// two_bit_num!(NumThresh);
// two_bit_num!(NumMask);
// two_bit_num!(NumLongTimer);
// two_bit_num!(NumShortTimer);

// pub trait DataSectionByte {
//     fn to_byte(&self) -> u8;
// }

// pub struct ConfigA {
//     num_thresh: NumThresh,
//     num_mask: NumMask,
//     num_long_timer: NumLongTimer,
//     num_short_timer: NumShortTimer,
// }

// impl DataSectionByte for ConfigA {
//     fn to_byte(&self) -> u8 {
//         (self.num_thresh.n() << 6
//             | self.num_mask.n() << 4
//             | self.num_long_timer.n() << 2
//             | self.num_short_timer.n()) as u8
//     }
// }

// pub struct ConfigB {}

#[bitfield]
pub struct FixedDataSection {
    // Config A
    pub num_threshes: B2,
    pub num_masks: B2,
    pub num_long_timers: B2,
    pub num_short_timers: B2,
    // Config B
    pub do_decimation: bool,
    pub do_extended_sinmux: bool,
    pub do_integrate_angles: bool,
    pub do_previous_axis_sign: bool,
    #[skip]
    _zero: B1,
    #[skip(setters)]
    pub is_stopped: B1,
    #[skip]
    _unused: B1,
    #[skip(setters)]
    pub jump: B1,
    // Size
    pub program_size: B8,
    // Settings
    #[skip(setters)]
    pub mask_sel: B2,
    #[skip(setters)]
    pub is_signed: B1,
    #[skip(setters)]
    pub do_reset_tam_on_next: B1,
    #[skip(setters)]
    pub do_use_thresh_3: B1,
    #[skip(setters)]
    pub input_select: B3,
    // Reset pointer
    #[skip(setters)]
    pub reset_pointer: B8,
    // Program pointer:
    #[skip(setters)]
    pub program_pointer: B8,
}
