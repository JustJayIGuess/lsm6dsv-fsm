use crate::resources::FsmResource;

/* ----------------------------- Extended Inputs ---------------------------- */
/// A trait implemented on types that indicate the presence of the extended
/// SINMUX resource.
pub trait AnyInputs: FsmResource {}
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
}
impl AnyInputs for NormalInputs {}

/// Use extended inputs to the FSM. This allows you to take the long counter
/// as input to the FSM and use the
/// [`ManyConditionsPerSample`](`crate::instructions::ConditionsPerSample::ManyConditionsPerSample`)
/// mode.
pub struct ExtendedInputs;
impl FsmResource for ExtendedInputs {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl AnyInputs for ExtendedInputs {}
impl HasExtendedInputs for ExtendedInputs {}

/* ---------------------------- Angle Integration --------------------------- */
/// A trait implemented on types that indicate whether the angle integration
/// feature is enabled.
pub trait AnyAngleIntegration: FsmResource {}
/// A trait implemented on types that confirm that angles should be integrated.
pub trait HasAngleIntegration: AnyAngleIntegration {}

/// Don't use angle integration. Note that this prevents you from using the
/// [`ClearIntegratedGyroscope`][`crate::instructions::FsmInstruction::ClearIntegratedGyroscope`]
/// instruction or selecting integrated angles as FSM input.
pub struct NoAngleIntegration;
impl FsmResource for NoAngleIntegration {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl AnyAngleIntegration for NoAngleIntegration {}

/// Use angle integration. This allows you to select [`IntegratedGyroscope`](`crate::instructions::FsmSource::IntegratedGyroscope`)
/// as the FSM input. Note that to use the [`ClearIntegratedGyroscope`](`crate::instructions::FsmInstruction::ClearIntegratedGyroscope`)
/// command, the FSM must also have [`StorePreviousAxisSign`] enabled.
pub struct DoIntegrateAngles;
impl FsmResource for DoIntegrateAngles {
    const VARIABLE_DATA_SIZE: usize = 10;
}
impl AnyAngleIntegration for DoIntegrateAngles {}
impl HasAngleIntegration for DoIntegrateAngles {}

/* --------------------------- Previous Axis Sign --------------------------- */
/// A trait implemented on types that indicate whether the previous axis sign
/// (and other extra information) is stored.
pub trait AnyPreviousAxisSign: FsmResource {}
/// A type implemented on types that confirm that the previous axis sign and
/// other extra information is stored.
pub trait HasPreviousAxisSign: AnyPreviousAxisSign {}

/// Don't store the previous axis sign and other extra information.
pub struct NoPreviousAxisSign;
impl FsmResource for NoPreviousAxisSign {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl AnyPreviousAxisSign for NoPreviousAxisSign {}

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
}
impl AnyPreviousAxisSign for StorePreviousAxisSign {}
impl HasPreviousAxisSign for StorePreviousAxisSign {}
