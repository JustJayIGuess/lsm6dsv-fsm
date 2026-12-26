//! Note that this file is incomplete - it will be updated to be similar
//! to thresh.rs eventually.

use modular_bitfield::bitfield;

use crate::fsm_resources::FsmResource;

/// An axis mask. These control which axes are considered in instructions
/// measuring the input data.\
/// This is not exposed to users as it is annoying to construct using builder
/// patterns.
#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskBitfield {
    pub pos_x: bool,
    pub neg_x: bool,
    pub pos_y: bool,
    pub neg_y: bool,
    pub pos_z: bool,
    pub neg_z: bool,
    pub pos_v: bool,
    pub neg_v: bool,
}

/// An axis mask. These control which axes are considered in instructions
/// measuring the input data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mask {
    /// Enables the positive x-axis.
    pub pos_x: bool,
    /// Enables the negative x-axis.
    pub neg_x: bool,
    /// Enables the positive y-axis.
    pub pos_y: bool,
    /// Enables the negative y-axis.
    pub neg_y: bool,
    /// Enables the positive z-axis.
    pub pos_z: bool,
    /// Enables the negative z-axis.
    pub neg_z: bool,
    /// Enables the positive v-axis.\
    /// For accelerometer data, this is the magnitude of the acceleration
    /// vector.
    pub pos_v: bool,
    /// Enables the negative v-axis.\
    /// For accelerometer data, this is the negative of the magnitude of
    /// the acceleration vector.
    pub neg_v: bool,
}

impl From<Mask> for MaskBitfield {
    fn from(value: Mask) -> Self {
        MaskBitfield::new()
            .with_pos_x(value.pos_x)
            .with_neg_x(value.neg_x)
            .with_pos_y(value.pos_y)
            .with_neg_y(value.neg_y)
            .with_pos_z(value.pos_z)
            .with_neg_z(value.neg_z)
            .with_pos_v(value.pos_v)
            .with_neg_v(value.neg_v)
    }
}

/// A trait implemented by types representing a mask resource.
pub trait MaskResource: FsmResource {}
/// A trait implemented by types representing a mask resource with
/// at least one mask.
pub trait HasOneMask: MaskResource {}
/// A trait implemented by types representing a mask resource with
/// at least two masks.
pub trait HasTwoMasks: HasOneMask {}
/// A trait implemented by types representing a mask resource with
/// at least three masks.s
pub trait HasThreeMasks: HasTwoMasks {}

/// A type representing FSMs with no masks.
pub struct NoMasks;
impl FsmResource for NoMasks {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl MaskResource for NoMasks {}

/// A type representing FSMs with one mask.
pub struct OneMask(pub Mask);
impl FsmResource for OneMask {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl MaskResource for OneMask {}
impl HasOneMask for OneMask {}

/// A type representing FSMs with two masks.
pub struct TwoMasks(pub Mask, pub Mask);
impl FsmResource for TwoMasks {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl MaskResource for TwoMasks {}
impl HasOneMask for TwoMasks {}
impl HasTwoMasks for TwoMasks {}

/// A type representing FSMs with three masks.
pub struct ThreeMasks(pub Mask, pub Mask, pub Mask);
impl FsmResource for ThreeMasks {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl MaskResource for ThreeMasks {}
impl HasOneMask for ThreeMasks {}
impl HasTwoMasks for ThreeMasks {}
impl HasThreeMasks for ThreeMasks {}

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
impl From<ThreeMasks> for TwoMasks {
    fn from(value: ThreeMasks) -> Self {
        TwoMasks(value.0, value.1)
    }
}
