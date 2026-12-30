//! An example implementing the 'toggle' example given in AN5907 section 11.1.

use lsm6dsv_fsm::{
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    instructions::InterruptMode,
    resources::{
        Mask, NoAngleIntegration, NoDecimation, NormalInputs, OneMask, OneShortTimerNoLongTimer,
        OneThresh, StorePreviousAxisSign,
    },
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = FsmProgrammer::new(
        OneThresh(1.1),
        OneMask(Mask {
            pos_v: true,
            ..Default::default()
        }),
        OneShortTimerNoLongTimer(120),
        NoDecimation,
        NormalInputs,
        NoAngleIntegration,
        StorePreviousAxisSign,
    );

    fsm.set_interrupt_mode(InterruptMode::NoInterruptFromSettingOUTS)?;
    fsm.set_register_value(0x10, 0x63)?;
    fsm.set_register_value(0x11, 0x00)?;
    fsm.reset_or_next(fsm.conditions().never_or().any_greater_thresh1_or3())?;
    fsm.set_register_value(0x10, 0x06)?;
    fsm.set_register_value(0x11, 0x06)?;
    fsm.set_reset_pointer_to_next()?;
    fsm.reset_or_next(
        fsm.conditions()
            .any_greater_thresh1_or3_or()
            .short_timer3_done(),
    )?;
    fsm.clear_reset_pointer()?;
    fsm.restart_and_reset_tam()?;
    fsm.stop_and_signal()?;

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
