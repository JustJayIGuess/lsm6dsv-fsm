use half::f16;
use lsm6dsv_fsm::{
    fsm::{Fsm, FsmOutOfProgramMemoryError},
    fsm_resources::{Mask, OneMask, OneThresh, TwoThreshes},
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = Fsm::new(
        TwoThreshes(0.5, 1.0),
        OneMask(Mask {
            neg_x: true,
            pos_v: true,
            ..Default::default()
        }),
    );

    let addr_set_thr = fsm.set_thresh_1(0.75)?;

    Ok(())
}
