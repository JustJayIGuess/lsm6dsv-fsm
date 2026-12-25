use half::f16;
use heapless::Vec;

use crate::{
    fsm_resources::{HasOneThresh, HasThreeThreshes, HasTwoThreshes, NumMasks, NumThreshes},
    instructions::FsmInstruction,
};

/// The maximum number of instructions possible in a program, in bytes
const MAX_INSTRUCTIONS: usize = 250;
/// The size of the fixed data section, in bytes
const FIXED_DATA_SECTION_SIZE: usize = 6;

/// A single Finite State Machine (FSM).
/// The type generics indicate which resources are available to this FSM.
#[derive(Debug)]
pub struct Fsm<T: NumThreshes, M: NumMasks> {
    threshes: T,
    masks: M,
    instructions: Vec<FsmInstruction, MAX_INSTRUCTIONS>,
    program_length: usize,
}

// Applies to all Fsm's
impl<T: NumThreshes, M: NumMasks> Fsm<T, M> {
    /// Create a new [`Fsm`]
    pub fn new(threshes: T, masks: M) -> Self {
        Self {
            threshes,
            masks,
            instructions: Vec::new(),
            program_length: FIXED_DATA_SECTION_SIZE + T::VARIABLE_DATA_SIZE + M::VARIABLE_DATA_SIZE,
        }
    }

    // This is not exposed as it is unchecked - it should not be possible for users to
    // add instructions that require resources that this Fsm doesn't possess
    fn push_instruction(&mut self, instruction: FsmInstruction) -> Result<(), FsmInstruction> {
        self.program_length += instruction.byte_len();
        self.instructions.push(instruction)
    }
}

/* --------------------------- Not yet implemented -------------------------- */
// The following are examples of how I'll impl functionality for FSMs with different
// resources present.

// Impl that will apply to all FSMs that have at least one thresh as a resource.
impl<T: HasOneThresh, M: NumMasks> Fsm<T, M> {
    // Example of how instructions will be done
    pub fn set_thresh_1(&mut self, thresh: f16) -> Result<(), FsmInstruction> {
        self.push_instruction(FsmInstruction::SetThresh1(thresh))
    }
    // ^ instruction should be done like this so that only valid instructions
    // (instructions where the require resources are present in the FSM) can be
    // added to the program.
}

// Impl that will apply to all FSMs that have at least two threshes as a resource.
impl<T: HasTwoThreshes, M: NumMasks> Fsm<T, M> {}

// Impl that will apply to all FSMs that have at least three threshes as a resource.
impl<T: HasThreeThreshes, M: NumMasks> Fsm<T, M> {}
