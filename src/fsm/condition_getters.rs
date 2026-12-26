use crate::{conditions::Condition, fsm::Fsm};

// impl Fsm<TH, MA, TI> {
//     pub fn never(&self) -> Condition {
//         Condition::Never
//     }
// }
// /// Wait until (long) timer 1 done.\
// /// Requires resources: TimeCounter, Timer1.\
// /// Called `TI1` in AN5907
// Timer1Done = 0x1,
// /// Wait until (long) timer 2 done.\
// /// Requires resources: TimeCounter, Timer1, Timer2.\
// /// Called `TI2` in AN5907
// Timer2Done = 0x2,
// /// Wait until (short) timer 3 done.\
// /// Requires resources: TimeCounter, Timer3.\
// /// Called `TI3` in AN5907
// Timer3Done = 0x3,
// /// Wait until (short) timer 4 done.\
// /// Requires resources: TimeCounter, Timer3, Timer4.\
// /// Called `TI4` in AN5907
// Timer4Done = 0x4,
// /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh1
// /// (or Thresh3 if it is selected over Thresh1).\
// /// Requires resources: Thresh1, MaskA.\
// /// Called `GNTH1` in AN5907
// AnyGreaterThresh1Or3 = 0x5,
// /// Wait until any axis (as per the selected mask) becomes greater than or equal to Thresh2.\
// /// Requires resources: Thresh1, Thresh2, MaskA.\
// /// Called `GNTH2` in AN5907
// AnyGreaterThresh2 = 0x6,
// /// Wait until any axis (as per the selected mask) becomes less than Thresh1
// /// (or Thresh3 if it is selected over Thresh1).\
// /// Requires resources: Thresh1, MaskA.\
// /// Called `LNTH1` in AN5907
// AnyLessThresh1Or3 = 0x7,
// /// Wait until any axis (as per the selected mask) becomes less than Thresh2.\
// /// Requires resources: Thresh1, Thresh2, MaskA.\
// /// Called `LNTH2` in AN5907
// AnyLessThresh2 = 0x8,
// /// Wait until all axes (as per the selected mask) become greater than or equal to Thresh1
// /// (or Thresh3 if it is selected over Thresh1).\
// /// Require resources: Thresh1, MaskA.\
// /// Called `GLTH1` in AN5907
// AllGreaterThresh1Or3 = 0x9,
// /// Wait until all axes (as per the selected mask) become less than Thresh1
// /// (or Thresh3 if it is selected over Thresh1).\
// /// Require resources: Thresh1, MaskA.\
// /// Called `LLTH1` in AN5907
// AllLessThresh1Or3 = 0xa,
// /// Wait until any axis (as per the selected mask) becomes greater than or equal to -Thresh1
// /// (or -Thresh3 if it is selected over Thresh1).\
// /// Require resources: Thresh1, MaskA.\
// /// Called `GRTH1` in AN5907
// AnyGreaterNegThresh1Or3 = 0xb,
// /// Wait until any axis (as per the selected mask) becomes less than -Thresh1
// /// (or -Thresh3 if it is selected over Thresh1).\
// /// Require resources: Thresh1, MaskA.\
// /// Called `LRTH1` in AN5907
// AnyLessNegThresh1Or3 = 0xc,
// /// Wait until any axis (as per the selected mask) crosses zero with positive slope.\
// /// Requires resources: PreviousAxisSign.\
// /// Called `PZC`.
// PositiveZeroCrossing = 0xd,
// /// Wait until any axis (as per the selected mask) crosses zero with negative slope.\
// /// Requires resources: PreviousAxisSign.\
// /// Called `NZC`.
// NegativeZeroCrossing = 0xe,
