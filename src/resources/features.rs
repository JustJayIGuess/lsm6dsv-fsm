use crate::resources::{FsmResource, VariableDataSectionError};

/* ----------------------------- Extended Inputs ---------------------------- */
/// A trait implemented on types that indicate the presence of the extended
/// SINMUX resource.
pub trait AnyInputs: FsmResource {
    /// Whether the FSM has extended inputs
    const EXTENDED_INPUTS: bool;
}
/// A trait implemented on types that confirm the presence of the extended
/// SINMUX resource.
pub trait HasExtendedInputs: AnyInputs {}

/// Use normal inputs to the FSM. Note that this prevents you from taking the
/// long counter as input to the FSM and from using
/// [`ManyConditionsPerSample`](`crate::instructions::ConditionsPerSample::ManyConditionsPerSample`)
/// mode.
pub struct NormalInputs;
impl FsmResource for NormalInputs {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyInputs for NormalInputs {
    const EXTENDED_INPUTS: bool = false;
}

/// Use extended inputs to the FSM. This allows you to take the long counter
/// as input to the FSM and use the
/// [`ManyConditionsPerSample`](`crate::instructions::ConditionsPerSample::ManyConditionsPerSample`)
/// mode.
pub struct ExtendedInputs;
impl FsmResource for ExtendedInputs {
    const VARIABLE_DATA_SIZE: usize = 2;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyInputs for ExtendedInputs {
    const EXTENDED_INPUTS: bool = true;
}
impl HasExtendedInputs for ExtendedInputs {}

/* --------------------------- Previous Axis Sign --------------------------- */
/// A trait implemented on types that indicate whether the previous axis sign
/// (and other extra information) is stored.
pub trait AnyPreviousAxisSign: FsmResource {
    /// Whether the previous axis sign (and other extra information) is stored.
    const PREVIOUS_AXIS_SIGN: bool;
}
/// A type implemented on types that confirm that the previous axis sign and
/// other extra information is stored.
pub trait HasPreviousAxisSign: AnyPreviousAxisSign {}

/// Don't store the previous axis sign and other extra information.
pub struct NoPreviousAxisSign;
impl FsmResource for NoPreviousAxisSign {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyPreviousAxisSign for NoPreviousAxisSign {
    const PREVIOUS_AXIS_SIGN: bool = false;
}

/// Store the previous axis sign and other extra information. This allows you to
/// use:
/// + [`ClearIntegratedGyroscope`](crate::instructions::FsmInstruction::ClearIntegratedGyroscope)
/// + [`SetTimerCounterMode`](crate::instructions::FsmInstruction::SetTimeCounterMode)
/// + [`SetInterruptMode`](crate::instructions::FsmInstruction::SetInterruptMode)
/// + [`PositiveZeroCrossing`](crate::conditions::Condition::PositiveZeroCrossing)
/// + [`NegativeZeroCrossing`](crate::conditions::Condition::NegativeZeroCrossing)
pub struct StorePreviousAxisSign;
impl FsmResource for StorePreviousAxisSign {
    const VARIABLE_DATA_SIZE: usize = 1;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        *buf.get_mut(0).ok_or(VariableDataSectionError)? = 0x00;
        Ok(())
    }
}
impl AnyPreviousAxisSign for StorePreviousAxisSign {
    const PREVIOUS_AXIS_SIGN: bool = true;
}
impl HasPreviousAxisSign for StorePreviousAxisSign {}
