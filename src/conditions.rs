//! Conditions that the FSM can apply to incoming data.

use modular_bitfield::{Specifier, bitfield};

/// A nibble-encoded condition checked on each sample arriving to the FSM.
/// This isn't exposed to users of the crate as [`Condition`]s should be
/// constructed through an [`fsm::Fsm`](`crate::fsm::Fsm`) instance to ensure
/// that conditions whose resources are not available are not created.
#[derive(Specifier, Debug, Clone, Copy, PartialEq, Eq)]
#[bits = 4]
pub(crate) enum Condition {
    /// This branch will never be taken.\
    /// Called `NOP` in AN5907
    Never = 0x0,
    /// Wait until (long) timer 1 done.\
    /// Requires resources: Time counter, Timer1.\
    /// Called `TI1` in AN5907
    LongTimer1Done = 0x1,
    /// Wait until (long) timer 2 done.\
    /// Requires resources: Time counter, Timer1, Timer2.\
    /// Called `TI2` in AN5907
    LongTimer2Done = 0x2,
    /// Wait until (short) timer 3 done.\
    /// Requires resources: Time counter, Timer3.\
    /// Called `TI3` in AN5907
    ShortTimer3Done = 0x3,
    /// Wait until (short) timer 4 done.\
    /// Requires resources: Time counter, Timer3, Timer4.\
    /// Called `TI4` in AN5907
    ShortTimer4Done = 0x4,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Requires resources: Thresh1, Mask A.\
    /// Called `GNTH1` in AN5907
    AnyGreaterThresh1Or3 = 0x5,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh2.\
    /// Requires resources: Thresh1, Thresh2, Mask A.\
    /// Called `GNTH2` in AN5907
    AnyGreaterThresh2 = 0x6,
    /// Wait until any axis (as per the selected mask) becomes less than Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Requires resources: Thresh1, Mask A.\
    /// Called `LNTH1` in AN5907
    AnyLessThresh1Or3 = 0x7,
    /// Wait until any axis (as per the selected mask) becomes less than Thresh2.\
    /// Requires resources: Thresh1, Thresh2, Mask A.\
    /// Called `LNTH2` in AN5907
    AnyLessThresh2 = 0x8,
    /// Wait until all axes (as per the selected mask) become greater than or equal to Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, Mask A.\
    /// Called `GLTH1` in AN5907
    AllGreaterThresh1Or3 = 0x9,
    /// Wait until all axes (as per the selected mask) become less than Thresh1
    /// (or Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, Mask A.\
    /// Called `LLTH1` in AN5907
    AllLessThresh1Or3 = 0xa,
    /// Wait until any axis (as per the selected mask) becomes greater than or equal to -Thresh1
    /// (or -Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, Mask A.\
    /// Called `GRTH1` in AN5907
    AnyGreaterNegThresh1Or3 = 0xb,
    /// Wait until any axis (as per the selected mask) becomes less than -Thresh1
    /// (or -Thresh3 if it is selected over Thresh1).\
    /// Require resources: Thresh1, Mask A.\
    /// Called `LRTH1` in AN5907
    AnyLessNegThresh1Or3 = 0xc,
    /// Wait until any axis (as per the selected mask) crosses zero with positive slope.\
    /// Requires resources: Previous Axis Sign.\
    /// Called `PZC`.
    PositiveZeroCrossing = 0xd,
    /// Wait until any axis (as per the selected mask) crosses zero with negative slope.\
    /// Requires resources: Previous Axis Sign.\
    /// Called `NZC`.
    NegativeZeroCrossing = 0xe,
}

/// A combination of two conditions indicating two possible directions
/// for control flow to take once one condition is valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Branch {
    /// The first condition
    pub(crate) condition_a: Condition,
    /// The second condition
    pub(crate) condition_b: Condition,
}

/// A combination of two conditions indicating two possible directions
/// for control flow to take once one condition is valid.
#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BranchBitfield {
    /// The second condition
    #[allow(unused)]
    condition_b: Condition,
    /// The first condition
    #[allow(unused)]
    condition_a: Condition,
}

impl From<Branch> for BranchBitfield {
    fn from(value: Branch) -> Self {
        Self::new()
            .with_condition_a(value.condition_a)
            .with_condition_b(value.condition_b)
    }
}
