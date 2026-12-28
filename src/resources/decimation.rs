use crate::resources::{FsmResource, VariableDataSectionError};

/// A trait implemented on types that indicate the presence of the decimation
/// resource.
pub trait AnyDecimation: FsmResource {
    /// Whether this FSM has decimation enabled.
    const DECIMATION: bool;
}
/// A trait implemented on types that confirm the presence of the decimation
/// resource.
pub trait HasDecimation: AnyDecimation {}

/// Don't use decimation.
pub struct NoDecimation;
impl FsmResource for NoDecimation {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyDecimation for NoDecimation {
    const DECIMATION: bool = false;
}

/// Use a sample decimation.
pub struct DoDecimation(pub u8);
impl FsmResource for DoDecimation {
    const VARIABLE_DATA_SIZE: usize = 2;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        *buf.get_mut(0).ok_or(VariableDataSectionError)? = self.0;
        Ok(())
    }
}
impl AnyDecimation for DoDecimation {
    const DECIMATION: bool = true;
}
impl HasDecimation for DoDecimation {}
