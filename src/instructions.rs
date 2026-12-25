//! Definitions and functionality regarding FSM instructions written to the
//! instruction section.

use half::f16;
use heapless::Vec;
use modular_bitfield::{Specifier, bitfield};

use crate::fsm_resources::Mask;

/// Identifiers for the three masks that can be stored in the variable data
/// section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskID {
    /// The first mask.
    MaskA,
    /// The second mask. [MaskA](`MaskID::MaskA`) must also be present
    /// for this to be present.
    MaskB,
    /// The third mask. [MaskA](`MaskID::MaskA`) and [MaskB](`MaskID::MaskB`)
    /// must each also be present for this to be present.
    MaskC,
}

/// Whether the FSM will use Thresh1 or Thresh2 when checking conditions
/// such as `GNTH1` ([`Condition::AnyGreaterThresh1Or3`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Thresh1Or3ID {
    /// Use Thresh1 and ignore Thresh3 if present.
    #[default]
    One,
    /// Use Thresh3 instead of Thresh1.
    Three,
}

/// Which comparison mode the FSM will use when checking conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComparisonMode {
    /// Compare absolute values of threshold and value.
    Unsigned,
    /// Compare signed values of threshold and value.
    #[default]
    Signed,
}

/// Whether to preserve or reset the Temporary Axis Mask (TAM) when
/// a `next` condition becomes valid in a [`FsmInstruction::ResetOrNext`]
/// instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TAMResetMode {
    /// Preserve the TAM when a `next` condition becomes valid.
    #[default]
    PreserveOnNext,
    /// Reset the TAM to the selected mask when a `next` condition
    /// becomes valid.
    ResetOnNext,
}

/// Possible sources for data that the FSM will process. Note that
/// [`FsmSource::LongCounterValue`] requires the `ExtendedSinmux`
/// feature to be enabled (TODO).\
/// Note that this is referred to as `SINMUX` in AN5907.
#[derive(Specifier, Debug, Clone, Copy, PartialEq, Eq)]
#[bits = 8]
pub enum FsmSource {
    /// Take accelerometer as input (in `g`s).
    Accelerometer = 0x0,
    /// Take gyroscope as input (in `rad/s`).
    Gyroscope = 0x1,
    /// Take external sensor data as input.
    ExternalSensor = 0x2,
    /// Take integrated gyroscope angles as input (in `rad`s).
    IntegratedGyroscope = 0x7,
    /// Take the long counter value as input (requires `ExtendedSinmux`) (TODO).
    LongCounterValue = 0x8,
}

/// Controls the number of conditions that can be executed per incoming
/// sample.\
/// Note that this is referred to as `THRXYZ0/THRXYZ1` in AN5907.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConditionsPerSample {
    /// Execute only a single condition per incoming sample, then wait for a
    /// new sample.
    #[default]
    OneConditionPerSample,
    /// Execute conditions on any single sample until this setting is set back to
    /// [`ConditionsPerSample::ManyConditionsPerSample`].
    ManyConditionsPerSample,
}

/// Whether to preserve or reset the time counter when a `next` condition becomes
/// valid in a [`FsmInstruction::ResetOrNext`] instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeCounterMode {
    /// Reset the time counter when `next` conditions become valid.
    #[default]
    ResetOnNext,
    /// Preserve the time counter when `next` conditions becomes valid.
    PreserveOnNext,
}

/// Which conditions should lead to interrupt generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InterruptMode {
    /// Generate an interrupt any time the OUTS register for this FSM is
    /// written to (even if it remains the same as the previous value).
    #[default]
    InterruptIfOUTSUpdated,
    /// Generate an interrupt any time the OUTS register for this FSM is
    /// written to and the new value is different to the previous value.
    InterruptIfOUTSChanged,
    /// Don't generate interrupts when the OUTS register is written to.
    NoInterruptFromSettingOUTS,
}

/// A single instruction in the instruction section of a finite state
/// machine. Instructions are sometimes referred to as states in
/// application notes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum FsmInstruction {
    /// The end state of an FSM. Executing this instruction also
    /// generates an interrupt depending on the [`InterruptMode`] after
    /// writing the TAM to the OUTS register for this FSM.\
    /// Called `STOP` in AN5907.\
    /// This instruction takes up one byte.
    #[default]
    StopAndSignal,
    /// Redirects execution to the reset pointer and writes the TAM to
    /// the OUTS register of this FSM, possibly generating an interrupt
    /// depending on the [`InterruptMode`].\
    /// Called `CONT` in AN5907.\
    /// This instruction takes up one byte.
    Continue,
    /// Redirects execution to the reset pointer and writes the TAM to
    /// the OUTS register of this FSM, possibly generating an interrupt
    /// depending on the [`InterruptMode`]. This instruction also resets
    /// the TAM to its default value.\
    /// Called `CONTREL` in AN5907.\
    /// This instruction takes up one byte.
    ContinueAndResetTAM,
    /// Sets the reset pointer to the next instruction.\
    /// Called `SRP` in AN5907.\
    /// This instruction takes up one byte.
    SetResetPointerToNext,
    /// Sets the reset pointer to the first instruction of the program.\
    /// Called `CRP` in AN5907.\
    /// This instruction takes up one byte.
    ClearResetPointer,
    /// Edit the configuration of the current state machine. Address 0x00
    /// refers to the CONFIG_A byte.\
    /// Called `SETP` in AN5907.\
    /// This instruction takes up three bytes.
    SetFsmParameter {
        /// The address of the parameter, relative to the CONFIG_A byte
        /// of the FSM.
        addr: u8,
        /// The value to write at `addr`.
        value: u8,
    },
    /// This instruction takes up three bytes. TODO
    SetRegisterValue {
        /// The address of the register, TODO
        addr: u8,
        /// The value to write to the register TODO
        value: u8,
    },
    /// Select which mask will be used.\
    /// Corresponds to instructions `SELMA`, `SELMB` and `SELMC` in
    /// AN5907.\
    /// This instruction takes up one byte.
    SelectMask(MaskID),
    /// Output the current TAM to this FSM's OUTS register and generate
    /// an interrupt depending on the current [`InterruptMode`].\
    /// Called `OUTC` in AN5907.\
    /// This instruction takes up one byte.
    OutputAndSignal,
    /// Set a new value for Thresh1.\
    /// Called `STHR1` in AN5907.\
    /// This instruction takes up three bytes.
    SetThresh1(f16),
    /// Set a new value for Thresh2.\
    /// Called `STHR2` in AN5907.\
    /// This instruction takes up three bytes.
    SetThresh2(f16),
    /// Select whether Thresh1 or Thresh3 will be used for threshold
    /// comparisons.\
    /// Corresponds to `SELTHR1` and `SELTHR3` in AN5907.\
    /// This instruction takes up one byte.
    SelectThresh1Or3(Thresh1Or3ID),
    /// Reset the Temporary Axis Mask (TAM) to the selected mask.\
    /// Called `REL` in AN5907.\
    /// This instruction takes up one byte.
    ResetTAM,
    /// Set the threshold comparison mode:
    /// + If set to [`ComparisonMode::Unsigned`], the absolute values of
    /// the value and threshold are compared.
    /// + If set to [`ComparisonMode::Signed`], the signed values of the
    /// value and threshold are compared.\
    /// Corresponds to `SSIGN0` and `SSIGN1` in AN5907.\
    /// This instruction takes up one byte.
    SetComparisonMode(ComparisonMode),
    /// Set the Temporary Axis Mask (TAM) reset mode:
    /// + If set to [`TAMResetMode::PreserveOnNext`], the TAM remains
    /// unchanged when a `next` condition is taken.
    /// + If set to [`TAMResetMode::ResetOnNext`], the TAM is reset
    /// to the selected mask when a `next` condition is taken.\
    /// Corresponds to `SRTAM0` and `SRTAM1` in AN5907.\
    /// This instruction takes up one byte.
    SetTAMResetMode(TAMResetMode),
    /// Two bytes
    SetFsmSource(FsmSource),
    /// Two bytes
    SetTimer3(u8),
    /// Two bytes
    SetTimer4(u8),
    /// One byte
    IncrementLongCounter,
    /// One byte
    DecrementLongCounter,
    /// One byte
    ResetLongCounter,
    /// One byte
    SetConditionsPerSample(ConditionsPerSample),
    /// Four bytes
    Jump {
        /// The two conditions for the jump.
        condition: Branch,
        /// The address to jump to if condition A becomes valid.
        jump_addr_a: u8,
        /// The address to jump to if condition B becomes valid.
        jump_addr_b: u8,
    },
    /// One byte
    ClearIntegratedGyroscope,
    /// Two bytes
    SetMaskA(Mask),
    /// Two bytes
    SetMaskB(Mask),
    /// Two bytes
    SetMaskC(Mask),
    /// One byte
    SetTimeCounterMode(TimeCounterMode),
    /// One byte
    SetInterruptMode(InterruptMode),
    /// One byte
    ResetOrNext(Branch),
}

/// A nibble-encoded condition checked on each sample arriving to the FSM.
#[derive(Specifier, Debug, Clone, Copy, PartialEq, Eq)]
#[bits = 4]
pub enum Condition {
    /// This branch will never be taken.\
    /// Called `NOP` in AN5907
    Never = 0x0,
    /// Wait until (long) timer 1 done.\
    /// Requires resources: TimeCounter, Timer1.\
    /// Called `TI1` in AN5907
    Timer1Done = 0x1,
    /// Wait until (long) timer 2 done.\
    /// Requires resources: TimeCounter, Timer1, Timer2.\
    /// Called `TI2` in AN5907
    Timer2Done = 0x2,
    /// Wait until (short) timer 3 done.\
    /// Requires resources: TimeCounter, Timer3.\
    /// Called `TI3` in AN5907
    Timer3Done = 0x3,
    /// Wait until (short) timer 4 done.\
    /// Requires resources: TimeCounter, Timer3, Timer4.\
    /// Called `TI4` in AN5907
    Timer4Done = 0x4,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Requires resources: Thresh1, MaskA.\
    /// Called `GNTH1` in AN5907
    AnyGreaterThresh1Or3 = 0x5,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh2.\
    /// Requires resources: Thresh1, Thresh2, MaskA.\
    /// Called `GNTH2` in AN5907
    AnyGreaterThresh2 = 0x6,
    /// Wait until any axis (as per the selected mask) becomes less than Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Requires resources: Thresh1, MaskA.\
    /// Called `LNTH1` in AN5907
    AnyLessThresh1Or3 = 0x7,
    /// Wait until any axis (as per the selected mask) becomes less than Thresh2.\
    /// Requires resources: Thresh1, Thresh2, MaskA.\
    /// Called `LNTH2` in AN5907
    AnyLessThresh2 = 0x8,
    /// Wait until all axes (as per the selected mask) become greater than or equal to Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, MaskA.\
    /// Called `GLTH1` in AN5907
    AllGreaterThresh1Or3 = 0x9,
    /// Wait until all axes (as per the selected mask) become less than Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, MaskA.\
    /// Called `LLTH1` in AN5907
    AllLessThresh1Or3 = 0xa,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to -Thresh1
    /// (or -Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, MaskA.\
    /// Called `GRTH1` in AN5907
    AnyGreaterNegThresh1Or3 = 0xb,
    /// Wait until any axis (as per the selected mask) becomes less than -Thresh1
    /// (or -Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, MaskA.\
    /// Called `LRTH1` in AN5907
    AnyLessNegThresh1Or3 = 0xc,
    /// Wait until any axis (as per the selected mask) crosses zero with positive slope.\
    /// Requires resources: PreviousAxisSign.\
    /// Called `PZC`.
    PositiveZeroCrossing = 0xd,
    /// Wait until any axis (as per the selected mask) crosses zero with negative slope.\
    /// Requires resources: PreviousAxisSign.\
    /// Called `NZC`.
    NegativeZeroCrossing = 0xe,
}

/// A combination of two conditions indicating two possible directions
/// for control flow to take once one condition is valid.
#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Branch {
    /// The first condition
    pub condition_a: Condition,
    /// The second condition
    pub condition_b: Condition,
}

impl FsmInstruction {
    /// Convert this instruction to raw bytes to be written to the instructions section
    /// of the FSM
    pub fn to_bytes(&self) -> Vec<u8, 4> {
        let mut res = Vec::new();
        // cant wait for stable try blocks to make this easier
        let _: Result<(), u8> = (|| {
            match self {
                FsmInstruction::StopAndSignal => res.push(0x00)?,
                FsmInstruction::Continue => res.push(0x11)?,
                FsmInstruction::ContinueAndResetTAM => res.push(0x22)?,
                FsmInstruction::SetResetPointerToNext => res.push(0x33)?,
                FsmInstruction::ClearResetPointer => res.push(0x44)?,
                FsmInstruction::SetFsmParameter { addr, value } => {
                    res.push(0x55)?;
                    res.push(*addr)?;
                    res.push(*value)?;
                }
                FsmInstruction::SetRegisterValue { addr, value } => {
                    res.push(0xb5)?;
                    res.push(*addr)?;
                    res.push(*value)?;
                }
                FsmInstruction::SelectMask(mask_id) => res.push(match mask_id {
                    MaskID::MaskA => 0x66,
                    MaskID::MaskB => 0x77,
                    MaskID::MaskC => 0x88,
                })?,
                FsmInstruction::OutputAndSignal => res.push(0x99)?,
                FsmInstruction::SetThresh1(value) => {
                    res.push(0xaa)?;
                    let bytes = value.to_le_bytes();
                    res.push(bytes[0])?;
                    res.push(bytes[1])?;
                }
                FsmInstruction::SetThresh2(value) => {
                    res.push(0xbb)?;
                    let bytes = value.to_le_bytes();
                    res.push(bytes[0])?;
                    res.push(bytes[1])?;
                }
                FsmInstruction::SelectThresh1Or3(Thresh1Or3ID::One) => res.push(0xcc)?,
                FsmInstruction::SelectThresh1Or3(Thresh1Or3ID::Three) => res.push(0xdd)?,
                FsmInstruction::ResetTAM => res.push(0xff)?,
                FsmInstruction::SetComparisonMode(ComparisonMode::Unsigned) => res.push(0x12)?,
                FsmInstruction::SetComparisonMode(ComparisonMode::Signed) => res.push(0x13)?,
                FsmInstruction::SetTAMResetMode(TAMResetMode::PreserveOnNext) => res.push(0x14)?,
                FsmInstruction::SetTAMResetMode(TAMResetMode::ResetOnNext) => res.push(0x21)?,
                FsmInstruction::SetFsmSource(fsm_source) => {
                    res.push(0x23)?;
                    res.push(FsmSource::into_bytes(*fsm_source).unwrap())?;
                }
                FsmInstruction::SetTimer3(value) => {
                    res.push(0x24)?;
                    res.push(*value)?;
                }
                FsmInstruction::SetTimer4(value) => {
                    res.push(0x31)?;
                    res.push(*value)?;
                }
                FsmInstruction::IncrementLongCounter => res.push(0x34)?,
                FsmInstruction::DecrementLongCounter => res.push(0xfd)?,
                FsmInstruction::ResetLongCounter => res.push(0xf6)?,
                FsmInstruction::SetConditionsPerSample(
                    ConditionsPerSample::ManyConditionsPerSample,
                ) => res.push(0xf7)?,
                FsmInstruction::SetConditionsPerSample(
                    ConditionsPerSample::OneConditionPerSample,
                ) => res.push(0xf8)?,
                FsmInstruction::Jump {
                    condition,
                    jump_addr_a,
                    jump_addr_b,
                } => {
                    res.push(0x41)?;
                    res.push(condition.into_bytes()[0])?;
                    res.push(*jump_addr_a)?;
                    res.push(*jump_addr_b)?;
                }
                FsmInstruction::ClearIntegratedGyroscope => res.push(0x42)?,
                FsmInstruction::SetMaskA(mask) => {
                    res.push(0x43)?;
                    res.push(mask.into_bytes()[0])?;
                }
                FsmInstruction::SetMaskB(mask) => {
                    res.push(0xdf)?;
                    res.push(mask.into_bytes()[0])?;
                }
                FsmInstruction::SetMaskC(mask) => {
                    res.push(0xfe)?;
                    res.push(mask.into_bytes()[0])?;
                }
                FsmInstruction::SetTimeCounterMode(TimeCounterMode::ResetOnNext) => {
                    res.push(0x5b)?
                }
                FsmInstruction::SetTimeCounterMode(TimeCounterMode::PreserveOnNext) => {
                    res.push(0x7c)?
                }
                FsmInstruction::SetInterruptMode(InterruptMode::InterruptIfOUTSUpdated) => {
                    res.push(0xc7)?
                }
                FsmInstruction::SetInterruptMode(InterruptMode::InterruptIfOUTSChanged) => {
                    res.push(0xef)?
                }
                FsmInstruction::SetInterruptMode(InterruptMode::NoInterruptFromSettingOUTS) => {
                    res.push(0xf5)?
                }
                FsmInstruction::ResetOrNext(branch) => res.push(branch.into_bytes()[0])?,
            };
            Ok(())
        })();
        res
    }

    /// Return the number of bytes taken up by this instruction in the instructions section.
    pub fn byte_len(&self) -> usize {
        self.to_bytes().len()
    }
}
