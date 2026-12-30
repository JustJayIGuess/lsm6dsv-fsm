//! An example implementing the 'toggle' example given in AN5907 section 11.1.

use lsm6dsv_fsm::{
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    resources::{
        NoAngleIntegration, NoDecimation, NoMasks, NoPreviousAxisSign, NoThreshes, NormalInputs,
        OneShortTimerNoLongTimer,
    },
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = FsmProgrammer::new(
        NoThreshes,
        NoMasks,
        OneShortTimerNoLongTimer(16),
        NoDecimation,
        NormalInputs,
        NoAngleIntegration,
        NoPreviousAxisSign,
    );

    fsm.reset_or_next(fsm.conditions().never_or().short_timer3_done())?;
    fsm.restart_and_reset_tam()?;

    let fsm_bytes = fsm.compile().bytes;
    for byte in &fsm_bytes[..6] {
        println!("{byte:08b}");
    }
    println!("--------");
    for byte in &fsm_bytes[6..] {
        println!("{byte:02x}");
    }
    println!();

    Ok(())
}
