//! FSM resources are the features that must be enabled in the fixed data section
//! then configured in the variable data section. Some instructions require certain
//! resources to be configured.

mod mask;
mod thresh;

pub use mask::{Mask, NoMasks, MaskResource, OneMask, ThreeMasks, TwoMasks};
pub use thresh::{
    HasOneThresh, HasThreeThreshes, HasTwoThreshes, NoThreshes, ThreshResource, OneThresh,
    ThreeThreshes, TwoThreshes,
};

/// A resource for the FSM - these must be declared while the FSM is being
/// written to the chip as they affect the size of the variable data section.
pub trait FsmResource {
    /// The number of bytes allocated to this resource in the variable data section.
    const VARIABLE_DATA_SIZE: usize;
}
