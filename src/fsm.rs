//! Functionality regarding a single Finite State Machine (FSM)
//!
//! Note: eventually this will have functionality to emulate the FSM for testing.

mod available_conditions;

use crate::{
    fsm::available_conditions::FsmConditions,
    fsm_resources::{
        HasOneMask, HasOneThresh, HasThreeThreshes, HasTwoThreshes, MaskResource, ThreshResource,
        TimerResource,
    },
    instructions::{FsmAddress, FsmInstruction},
};

use heapless::Vec;

/// The maximum number of instructions possible in a program, in bytes
const MAX_INSTRUCTIONS: usize = 250;
/// The size of the fixed data section, in bytes
const FIXED_DATA_SECTION_SIZE: usize = 6;

/// A single Finite State Machine (FSM).
/// The type generics indicate which resources are available to this FSM.
#[derive(Debug)]
pub struct Fsm<TH: ThreshResource, MA: MaskResource, TI: TimerResource> {
    // The initial thresholds of this FSM. The values may change but
    // the number of thresholds cannot.
    initial_threshes: TH,
    // The initial masks of this FSM. The values may change but the
    // number of masks cannot.
    initial_masks: MA,
    // The initial timers of this FSM. The values may change but the
    // number of timers cannot.
    initial_timers: TI,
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
impl<TH: ThreshResource, MA: MaskResource, TI: TimerResource> Fsm<TH, MA, TI> {
    /// Create a new [`Fsm`]
    pub fn new(initial_threshes: TH, initial_masks: MA, initial_timers: TI) -> Self {
        Self {
            initial_threshes,
            initial_masks,
            initial_timers,
            instructions: Vec::new(),
            program_length: FIXED_DATA_SECTION_SIZE
                + TH::VARIABLE_DATA_SIZE
                + MA::VARIABLE_DATA_SIZE,
        }
    }

    /// Use this to get conditions that are available to this FSM.\
    /// Note that some conditions described in AN5907 will not be available as
    /// they require resources not present in this FSM.
    pub fn conditions(&self) -> FsmConditions<TH, MA, TI> {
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
impl<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> Fsm<TH, MA, TI> {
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
impl<TH: HasTwoThreshes, MA: MaskResource, TI: TimerResource> Fsm<TH, MA, TI> {
    /// Set a new value for Thresh2 in the FSM.
    pub fn set_thresh_2(&mut self, thresh: f32) -> Result<FsmAddress, FsmOutOfProgramMemoryError> {
        self.push_instruction(FsmInstruction::SetThresh2(thresh))
    }
}

// Impl that will apply to all FSMs that have at least three threshes as a resource.
impl<TH: HasThreeThreshes, MA: MaskResource, TI: TimerResource> Fsm<TH, MA, TI> {}
