use crate::resources::{FsmResource, VariableDataSectionError};
use half::f16;

/// A trait implemented on types that indicate whether the angle integration
/// feature is enabled.
pub trait AnyAngleIntegration: FsmResource {
    /// Whether this FSM should integrate the gyroscope to provide angles.
    const INTEGRATE_ANGLES: bool;
}
/// A trait implemented on types that confirm that angles should be integrated.
pub trait HasAngleIntegration: AnyAngleIntegration {}

/// Don't use angle integration. Note that this prevents you from using the
/// [`ClearIntegratedGyroscope`][`crate::instructions::FsmInstruction::ClearIntegratedGyroscope`]
/// instruction or selecting integrated angles as FSM input.
pub struct NoAngleIntegration;
impl FsmResource for NoAngleIntegration {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyAngleIntegration for NoAngleIntegration {
    const INTEGRATE_ANGLES: bool = false;
}

/// Use angle integration. This allows you to select [`IntegratedGyroscope`](`crate::instructions::FsmSource::IntegratedGyroscope`)
/// as the FSM input. Note that to use the [`ClearIntegratedGyroscope`](`crate::instructions::FsmInstruction::ClearIntegratedGyroscope`)
/// command, the FSM must also have [`StorePreviousAxisSign`] enabled.\
/// Pass the `FSM_ODR` cycle time in seconds to the inner float (delta t).
pub struct DoIntegrateAngles(pub f32);
impl FsmResource for DoIntegrateAngles {
    const VARIABLE_DATA_SIZE: usize = 10;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        buf.get_mut(..2)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.0).to_le_bytes());
        Ok(())
    }
}
impl AnyAngleIntegration for DoIntegrateAngles {
    const INTEGRATE_ANGLES: bool = true;
}
impl HasAngleIntegration for DoIntegrateAngles {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_variable_data_section() -> Result<(), VariableDataSectionError> {
        let angles = DoIntegrateAngles(0.00088071823);
        let mut buf = [0u8; DoIntegrateAngles::VARIABLE_DATA_SIZE];
        angles.write_variable_data(&mut buf)?;
        assert_eq!(buf[..2], half::f16::from_f32(angles.0).to_le_bytes());
        assert_eq!(buf[2..], [0x00; 8]);
        Ok(())
    }
}
