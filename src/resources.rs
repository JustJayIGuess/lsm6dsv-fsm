//! FSM resources are the features that must be enabled in the fixed data section
//! then configured in the variable data section. Some instructions require certain
//! resources to be configured.

mod angle_integration;
mod decimation;
mod features;
mod mask;
mod thresh;
mod timer;

pub use angle_integration::*;
pub use decimation::*;
pub use features::*;
pub(crate) use mask::MaskBitfield;
pub use mask::{
    AnyMasks, HasOneMask, HasThreeMasks, HasTwoMasks, Mask, NoMasks, OneMask, ThreeMasks, TwoMasks,
};
pub use thresh::*;
pub use timer::*;

/// An error indicating that there was an error in building the variable data section.
#[derive(Debug)]
pub struct VariableDataSectionError;

/// A resource for the FSM - these must be declared while the FSM is being
/// written to the chip as they affect the size of the variable data section.
pub trait FsmResource {
    /// The number of bytes allocated to this resource in the variable data section.
    const VARIABLE_DATA_SIZE: usize;

    /// Write this resource as bytes to a buffer to fill the variable data section.
    /// # Errors
    /// Returns [`VariableDataSectionError`] `Err` type if the variable data section for
    /// this resource could not be written to `buf` for any reason.
    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError>;
}
