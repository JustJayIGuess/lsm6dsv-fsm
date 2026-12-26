//! FSM resources are the features that must be enabled in the fixed data section
//! then configured in the variable data section. Some instructions require certain
//! resources to be configured.

mod mask;
mod thresh;

pub(crate) use mask::MaskBitfield;
pub use mask::{Mask, MaskResource, NoMasks, OneMask, ThreeMasks, TwoMasks};
pub use thresh::{
    HasOneThresh, HasThreeThreshes, HasTwoThreshes, NoThreshes, OneThresh, ThreeThreshes,
    ThreshResource, TwoThreshes,
};

/// A resource for the FSM - these must be declared while the FSM is being
/// written to the chip as they affect the size of the variable data section.
pub trait FsmResource {
    /// The number of bytes allocated to this resource in the variable data section.
    const VARIABLE_DATA_SIZE: usize;
}
