use lsm6dsv_fsm::{fsm::*, resources::*};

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
    let _addr_set_thr = fsm.set_thresh_1(0.75)?;

    Ok(())
}
