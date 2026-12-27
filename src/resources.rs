//! FSM resources are the features that must be enabled in the fixed data section
//! then configured in the variable data section. Some instructions require certain
//! resources to be configured.

mod decimation;
mod features;
mod fixed_data_section;
mod mask;
mod thresh;
mod timer;

pub use decimation::*;
pub use features::*;
pub(crate) use mask::MaskBitfield;
pub use mask::{
    AnyMasks, HasOneMask, HasThreeMasks, HasTwoMasks, Mask, NoMasks, OneMask, ThreeMasks, TwoMasks,
};
pub use thresh::*;
pub use timer::*;

/// A resource for the FSM - these must be declared while the FSM is being
/// written to the chip as they affect the size of the variable data section.
pub trait FsmResource {
    /// The number of bytes allocated to this resource in the variable data section.
    const VARIABLE_DATA_SIZE: usize;
}
