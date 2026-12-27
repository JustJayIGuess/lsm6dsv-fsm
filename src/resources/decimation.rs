use crate::resources::FsmResource;

/// A trait implemented on types that indicate the presence of the decimation
/// resource.
pub trait AnyDecimation: FsmResource {}
/// A trait implemented on types that confirm the presence of the decimation
/// resource.
pub trait HasDecimation: AnyDecimation {}

/// Don't use decimation.
pub struct NoDecimation;
impl FsmResource for NoDecimation {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl AnyDecimation for NoDecimation {}

/// Use a sample decimation.
pub struct DoDecimation(pub u8);
impl FsmResource for DoDecimation {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl AnyDecimation for DoDecimation {}
impl HasDecimation for DoDecimation {}
