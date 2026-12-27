//! Functionality regarding a single Finite State Machine (FSM)
//!
//! Note: eventually this will have functionality to emulate the FSM for testing.

mod available_conditions;

use core::marker::PhantomData;

use crate::{
    fsm::available_conditions::FsmConditions,
    instructions::{FsmAddress, FsmInstruction},
    resources::{
        AnyAngleIntegration, AnyDecimation, AnyInputs, AnyMasks, AnyPreviousAxisSign, AnyThreshes,
        AnyTimers, HasOneMask, HasOneThresh, HasTwoThreshes,
    },
};

use heapless::Vec;

/// The maximum number of instructions possible in a program, in bytes
const MAX_INSTRUCTIONS: usize = 250;
/// The size of the fixed data section, in bytes
const FIXED_DATA_SECTION_SIZE: usize = 6;

/// A single Finite State Machine (FSM).
/// The type generics indicate which resources are available to this FSM.
#[derive(Debug)]
#[allow(unused)]
pub struct Fsm<
    TH: AnyThreshes,
    MA: AnyMasks,
    TI: AnyTimers,
    DEC: AnyDecimation,
    XIN: AnyInputs,
    INT: AnyAngleIntegration,
    PAS: AnyPreviousAxisSign,
> {
    // The initial thresholds of this FSM. The values may change but
    // the number of thresholds cannot.
    initial_threshes: TH,
    // The initial masks of this FSM. The values may change but the
    // number of masks cannot.
    initial_masks: MA,
    // The initial timers of this FSM. The values may change but the
    // number of timers cannot.
    initial_timers: TI,
    // The decimation of the samples.
    decimation: DEC,

    // Boolean features
    _extended_inputs: PhantomData<XIN>,
    _angle_integration: PhantomData<INT>,
    _previous_axis_sign: PhantomData<PAS>,

    // The instructions added to the FSM program so far.
    instructions: Vec<FsmInstruction, MAX_INSTRUCTIONS>,
    // The length that the program will take up in memory so far.
    program_length: usize,
}

/// Error indicating that the FSM cannot fit more contents in its 256 bytes of
/// memory.
#[derive(Debug)]
pub struct FsmOutOfProgramMemoryError;

// Applies to all Fsm's
impl<
    THR: AnyThreshes,
    MSK: AnyMasks,
    TIM: AnyTimers,
    DEC: AnyDecimation,
    XIN: AnyInputs,
    INT: AnyAngleIntegration,
    PAS: AnyPreviousAxisSign,
> Fsm<THR, MSK, TIM, DEC, XIN, INT, PAS>
{
    /// Create a new [`Fsm`]
    pub fn new(
        initial_threshes: THR,
        initial_masks: MSK,
        initial_timers: TIM,
        decimation: DEC,
    ) -> Self {
        Self {
            initial_threshes,
            initial_masks,
            initial_timers,
            decimation,
            _extended_inputs: PhantomData,
            _angle_integration: PhantomData,
            _previous_axis_sign: PhantomData,
            instructions: Vec::new(),
            program_length: FIXED_DATA_SECTION_SIZE
                + THR::VARIABLE_DATA_SIZE
                + MSK::VARIABLE_DATA_SIZE
                + TIM::VARIABLE_DATA_SIZE
                + DEC::VARIABLE_DATA_SIZE
                + XIN::VARIABLE_DATA_SIZE
                + INT::VARIABLE_DATA_SIZE
                + PAS::VARIABLE_DATA_SIZE,
        }
    }

    /// Use this to get conditions that are available to this FSM.\
    /// Note that some conditions described in AN5907 may not be available if
    /// they require resources not present in this FSM instance.
    pub fn conditions(&self) -> FsmConditions<THR, MSK, TIM, PAS> {
        FsmConditions::new()
    }

    // This is not exposed as it is unchecked - it should not be possible for users to
    // add instructions that require resources that this Fsm doesn't possess
    // Note also: this might be changed to fn _(self) -> Self to consume the Fsm but idk yet.
    //
    /// Push an instruction to the FSM. If successful, this returns the FSM
    /// address of the instruction. If the FSM cannot fit the new instruction,
    /// an FsmOutOfProgramMemoryError is returned.
    fn push_instruction(
        &mut self,
        instruction: FsmInstruction,
    ) -> Result<FsmAddress, FsmOutOfProgramMemoryError> {
        let addr = FsmAddress(
            self.program_length
                .try_into()
                .or(Err(FsmOutOfProgramMemoryError))?,
        );
        self.program_length += instruction.byte_len();
        self.instructions
            .push(instruction)
            .and(Ok(addr))
            .or(Err(FsmOutOfProgramMemoryError))
    }
}

/* --------------------------- Not yet implemented -------------------------- */
// The following are examples of how I'll impl functionality for FSMs with different
// resources present.

// Impl that will apply to all FSMs that have at least one thresh and one mask
// as resources.
impl<
    THR: HasOneThresh,
    MSK: HasOneMask,
    TIM: AnyTimers,
    DEC: AnyDecimation,
    XIN: AnyInputs,
    INT: AnyAngleIntegration,
    PAS: AnyPreviousAxisSign,
> Fsm<THR, MSK, TIM, DEC, XIN, INT, PAS>
{
    // Example of how instructions will be done
    /// Set a new value for Thresh1 in the FSM.
    pub fn set_thresh_1(&mut self, thresh: f32) -> Result<FsmAddress, FsmOutOfProgramMemoryError> {
        self.push_instruction(FsmInstruction::SetThresh1(thresh))
    }
    // ^ instruction should be done like this so that only valid instructions
    // (instructions where the require resources are present in the FSM) can be
    // added to the program.
}

// Impl that will apply to all FSMs that have at least two threshes as a resource.
impl<
    THR: HasTwoThreshes,
    MSK: HasOneMask,
    TIM: AnyTimers,
    DEC: AnyDecimation,
    XIN: AnyInputs,
    INT: AnyAngleIntegration,
    PAS: AnyPreviousAxisSign,
> Fsm<THR, MSK, TIM, DEC, XIN, INT, PAS>
{
    /// Set a new value for Thresh2 in the FSM.
    pub fn set_thresh_2(&mut self, thresh: f32) -> Result<FsmAddress, FsmOutOfProgramMemoryError> {
        self.push_instruction(FsmInstruction::SetThresh2(thresh))
    }
}
