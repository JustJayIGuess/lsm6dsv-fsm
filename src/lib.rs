//! A crate for generating code to write to the LSM6DSV to use the on-board
//! finite state machines (FSMs).
//!
//! # Example Usage
//! The following generates identical code to that found in Section 11.3 of
//! AN5907, the application note for the LSM6DSV FSM.
//! ```rust
//! use lsm6dsv_fsm::{*, cluster::*, conditions::*, fsm::*, instructions::*, resources::*};
//! fn main() -> Result<(), FsmOutOfProgramMemoryError> {
//!     // Construct the FSM. The resources available to the FSM will be deduced at this
//!     // point. Read the docs for each resource to understand which instructions require
//!     // which resources.
//!     let mut fsm = FsmProgrammer::new(
//!         OneThresh(0.3), // An FSM with one threshold, with the default value 0.3
//!         OneMask(Mask {      // An FSM with one mask. Comparisons will be done with the x,
//!             pos_x: true,    // y and z axes.
//!             pos_y: true,
//!             pos_z: true,
//!             ..Default::default()
//!         }),
//!         OneShortTimerNoLongTimer(3),    // An FSM with one short timer which counts 3 samples.
//!         NoDecimation,   // Do not use sample decimation.
//!         NormalInputs,   // Do not use extended inputs features
//!         NoAngleIntegration, // Do not use angle integration feature
//!         NoPreviousAxisSign, // Do not store the previous axis sign or any other extra info.
//!     );
//! 
//!     // We now begin adding instructions to the our program:
//!     //   Set the comparison mode to unsigned. I.e., absolute values of thresholds and data
//!     //   will be compared.
//!     fsm.set_comparison_mode(ComparisonMode::Unsigned)?;
//!     //   Set the reset pointer to the next instruction.
//!     fsm.set_reset_pointer_to_next()?;
//!     //   Wait until a sample satisfies one of the following conditions:
//!     fsm.reset_or_next(
//!         // Go to reset pointer (this instruction in this case!) if abs of x,y or z axis is
//!         // greater than thresh1 (0.3g), or go to the next instruction if three samples
//!         // have been processed without a jump to the reset pointer.
//!         fsm.conditions()
//!             .any_greater_thresh1_or3_or()
//!             .short_timer3_done(),
//!     )?;
//!     //   Reaching this point means that the accelerometer has seen three consecutive samples with
//!     //   absolute values less than 0.3g, so we are in free fall. Then we generate an interrupt:
//!     fsm.output_and_signal()?;
//!     //   Wait until a sample arrives greater than 0.3g, then jump back to reset pointer and wait
//!     //   for the next free fall.
//!     fsm.reset_or_next(fsm.conditions().any_greater_thresh1_or3_or().never())?;
//!     //   The number of instruction bytes must be even, so we pad with a `STOP` instruction.
//!     fsm.stop_and_signal()?;
//! 
//!     // Create the cluster of FSMs. Up to 8 FSMs can be added here.
//!     let cluster = Cluster {
//!         data_rate: cluster::Odr::Hertz30,
//!         fsm_3: Some(FsmRoute::Int1(&fsm.compile())),
//!         ..Default::default()
//!     };
//! 
//!     // Write reg config to file. This can be read by
//!     // [`st-mems-reg-config-conv`](https://crates.io/crates/st-mems-reg-config-conv).
//!     if { let write_file = false; write_file } {
//!         std::fs::write(
//!             "free_fall_reg_config.json",
//!             cluster.export_to_json().unwrap(),
//!         )
//!         .unwrap();
//!     }
//! 
//!     Ok(())
//! }
//! ```

// #![no_std]
#![deny(missing_docs)]

pub mod cluster;
pub mod conditions;
pub mod fsm;
pub mod instructions;
pub mod resources;
