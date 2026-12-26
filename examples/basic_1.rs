use lsm6dsv_fsm::{
    fsm::{Fsm, FsmOutOfProgramMemoryError},
    fsm_resources::{Mask, NoTimers, OneMask, TwoThreshes},
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = Fsm::new(
        TwoThreshes(0.5, 1.0),
        OneMask(Mask {
            neg_x: true,
            pos_v: true,
            ..Default::default()
        }),
        NoTimers,
    );

    let _addr_set_thr = fsm.set_thresh_1(0.75)?;

    Ok(())
}
