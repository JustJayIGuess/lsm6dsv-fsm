use lsm6dsv_fsm::{fsm::*, instructions::FsmAddress, resources::*};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm: Fsm<_, _, _, _, NormalInputs, NoAngleIntegration, StorePreviousAxisSign> =
        Fsm::new(
            TwoThreshes(0.5, 1.0),
            OneMask(Mask {
                neg_x: true,
                pos_v: true,
                ..Default::default()
            }),
            NoShortTimersTwoLongTimers(10, 10),
            NoDecimation,
        );

    let _cond = fsm.conditions().positive_zero_crossing_or().never();
    let addr_set_thr = fsm.restart()?;
    fsm.stop_and_signal()?;
    fsm.jump(
        fsm.conditions().all_greater_thresh1_or3_or().never(),
        FsmAddress(0x10),
        addr_set_thr,
    )?;

    Ok(())
}
