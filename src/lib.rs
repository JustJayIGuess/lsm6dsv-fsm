//! A crate for generating code to write to the LSM6DSV to use the on-board
//! finite state machines (FSMs).

#![no_std]
#![deny(missing_docs)]

pub mod conditions;
mod fixed_data_section;
pub mod fsm;
pub mod fsm_resources;
pub mod instructions;
