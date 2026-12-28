use lsm6dsv_fsm::{
    fsm::{Fsm, FsmOutOfProgramMemoryError},
    instructions::ComparisonMode,
    resources::{
        Mask, NoAngleIntegration, NoDecimation, NoPreviousAxisSign, NormalInputs, OneMask,
        OneShortTimerNoLongTimer, OneThresh,
    },
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = Fsm::new(
        OneThresh(0.3),
        OneMask(Mask {
            pos_x: true,
            pos_y: true,
            pos_z: true,
            ..Default::default()
        }),
        OneShortTimerNoLongTimer(3),
        NoDecimation,
        NormalInputs,
        NoAngleIntegration,
        NoPreviousAxisSign,
    );

    fsm.set_comparison_mode(ComparisonMode::Unsigned)?;
    fsm.set_reset_pointer_to_next()?;
    fsm.reset_or_next(
        fsm.conditions()
            .any_greater_thresh1_or3_or()
            .short_timer3_done(),
    )?;
    fsm.output_and_signal()?;
    fsm.reset_or_next(fsm.conditions().any_greater_thresh1_or3_or().never())?;
    fsm.stop_and_signal()?;

    let fsm_bytes = fsm.encode_as_bytes();
    for byte in &fsm_bytes[..6] {
        println!("{:08b}", byte);
    }
    println!("--------");
    for byte in &fsm_bytes[6..] {
        println!("{:02x}", byte);
    }
    println!();

    Ok(())
}
