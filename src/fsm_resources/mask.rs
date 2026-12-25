//! Note that this file is incomplete - it will be updated to be similar
//! to thresh.rs eventually.

use modular_bitfield::bitfield;

use crate::fsm_resources::FsmResource;

/// An axis mask. These control which axes are considered in instructions
/// measuring the input data.
#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mask {
    pub pos_x: bool,
    pub neg_x: bool,
    pub pos_y: bool,
    pub neg_y: bool,
    pub pos_z: bool,
    pub neg_z: bool,
    pub pos_v: bool,
    pub neg_v: bool,
}
/// A trait implemented by types representing a mask resource.
pub trait MaskResource: FsmResource {}

/// A type representing FSMs with no masks.
pub struct NoMasks;
impl FsmResource for NoMasks {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl MaskResource for NoMasks {}
impl From<OneMask> for NoMasks {
    fn from(_value: OneMask) -> Self {
        Self
    }
}
impl From<TwoMasks> for NoMasks {
    fn from(_value: TwoMasks) -> Self {
        Self
    }
}
impl From<ThreeMasks> for NoMasks {
    fn from(_value: ThreeMasks) -> Self {
        Self
    }
}

/// A type representing FSMs with one mask.
pub struct OneMask(Mask);
impl FsmResource for OneMask {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl MaskResource for OneMask {}
impl From<TwoMasks> for OneMask {
    fn from(value: TwoMasks) -> Self {
        OneMask(value.0)
    }
}
impl From<ThreeMasks> for OneMask {
    fn from(value: ThreeMasks) -> Self {
        OneMask(value.0)
    }
}

/// A type representing FSMs with two masks.
pub struct TwoMasks(Mask, Mask);
impl FsmResource for TwoMasks {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl MaskResource for TwoMasks {}
impl From<ThreeMasks> for TwoMasks {
    fn from(value: ThreeMasks) -> Self {
        TwoMasks(value.0, value.1)
    }
}

/// A type representing FSMs with three masks.
pub struct ThreeMasks(Mask, Mask, Mask);
impl FsmResource for ThreeMasks {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl MaskResource for ThreeMasks {}
