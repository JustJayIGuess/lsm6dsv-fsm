//! Functionality regarding a single Finite State Machine (FSM)
//!
//! Note: eventually this will have functionality to emulate the FSM for testing.

mod available_conditions;
mod available_instructions;
mod fixed_data_section;

use crate::{
    fsm::{available_conditions::FsmConditions, fixed_data_section::FixedDataSection},
    instructions::{FsmAddress, FsmInstruction},
    resources::{
        AnyAngleIntegration, AnyDecimation, AnyInputs, AnyMasks, AnyPreviousAxisSign, AnyThreshes,
        AnyTimers, VariableDataSectionError,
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
pub struct FsmProgrammer<
    THR: AnyThreshes,
    MSK: AnyMasks,
    TIM: AnyTimers,
    DEC: AnyDecimation,
    XIN: AnyInputs,
    INT: AnyAngleIntegration,
    PAS: AnyPreviousAxisSign,
> {
    // The initial thresholds of this FSM. The values may change but
    // the number of thresholds cannot.
    initial_threshes: THR,
    // The initial masks of this FSM. The values may change but the
    // number of masks cannot.
    initial_masks: MSK,
    // The initial timers of this FSM. The values may change but the
    // number of timers cannot.
    initial_timers: TIM,
    // The decimation of the samples.
    decimation: DEC,
    // Whether to have extended SINMUX
    extended_inputs: XIN,
    // Whether to do angle integration.
    angle_integration: INT,
    // Whether to store previous axis sign (and extra info).
    previous_axis_sign: PAS,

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
> FsmProgrammer<THR, MSK, TIM, DEC, XIN, INT, PAS>
{
    /// Create a new [`Fsm`]
    pub fn new(
        initial_threshes: THR,
        initial_masks: MSK,
        initial_timers: TIM,
        decimation: DEC,
        extended_inputs: XIN,
        angle_integration: INT,
        previous_axis_sign: PAS,
    ) -> Self {
        Self {
            initial_threshes,
            initial_masks,
            initial_timers,
            decimation,
            extended_inputs,
            angle_integration,
            previous_axis_sign,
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
    // add instructions that require resources that this Fsm doesn't possess.
    //
    /// Push an instruction to the FSM. If successful, this returns the FSM
    /// address of the instruction. If the FSM cannot fit the new instruction,
    /// an [`FsmOutOfProgramMemoryError`] is returned.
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

    /// Encode this FSM program into bytes. If the program length is odd an
    /// extra [`FsmInstruction::StopAndSignal`] instruction will be added to
    /// make it even.
    /// # Panics
    /// Panics if the FSM entered an invalid state (program length greater
    /// than 256 bytes). This should not happen.
    pub fn compile(&mut self) -> FsmProgram {
        if !self.program_length.is_multiple_of(2) {
            // This shouldn't panic as inside this block we begin with
            // program_length <= 256 and program_length odd, so in fact we
            // have the more strict constraint program_length < 256.
            self.push_instruction(FsmInstruction::StopAndSignal)
                .unwrap();
        }

        let mut program = Vec::new();
        program
            .resize(self.program_length, 0)
            .expect("Program length exceeded 256 bytes.");

        // Fixed data section
        // I loathe this builder pattern but
        let fixed_data_section = FixedDataSection::new()
            .with_num_threshes(THR::NUM as u8)
            .with_num_masks(MSK::NUM as u8)
            .with_num_long_timers(TIM::NUM_LONG as u8)
            .with_num_short_timers(TIM::NUM_SHORT as u8)
            .with_do_decimation(DEC::DECIMATION)
            .with_do_extended_sinmux(XIN::EXTENDED_INPUTS)
            .with_do_integrate_angles(INT::INTEGRATE_ANGLES)
            .with_do_previous_axis_sign(PAS::PREVIOUS_AXIS_SIGN)
            .with_program_size(self.program_length as u8)
            .into_bytes();
        program[..6].copy_from_slice(&fixed_data_section);

        let mut idx = 6;

        // Variable data section
        let _ = (|| -> Result<(), VariableDataSectionError> {
            // Thresholds
            self.initial_threshes.write_variable_data(
                &mut program[idx..{
                    idx += THR::VARIABLE_DATA_SIZE;
                    idx
                }],
            )?;
            // Extended inputs. No data to write
            idx += XIN::VARIABLE_DATA_SIZE;
            // Masks
            self.initial_masks.write_variable_data(
                &mut program[idx..{
                    idx += MSK::VARIABLE_DATA_SIZE;
                    idx
                }],
            )?;
            // Angle integration
            self.angle_integration.write_variable_data(
                &mut program[idx..{
                    idx += INT::VARIABLE_DATA_SIZE;
                    idx
                }],
            )?;
            // Timers
            self.initial_timers.write_variable_data(
                &mut program[idx..{
                    idx += TIM::VARIABLE_DATA_SIZE;
                    idx
                }],
            )?;
            // Decimation
            self.decimation.write_variable_data(
                &mut program[idx..{
                    idx += DEC::VARIABLE_DATA_SIZE;
                    idx
                }],
            )?;
            // Previous axis sign. Nothing to write
            idx += PAS::VARIABLE_DATA_SIZE;

            Ok(())
        })();

        for instruction in &self.instructions {
            let bytes = instruction.to_bytes();
            program[idx..{
                idx += bytes.len();
                idx
            }]
                .copy_from_slice(&bytes);
        }

        FsmProgram { bytes: program }
    }
}

/// A compiled FSM program.
#[derive(Debug)]
pub struct FsmProgram {
    /// The raw bytes of the program.
    pub bytes: Vec<u8, 256>,
}
