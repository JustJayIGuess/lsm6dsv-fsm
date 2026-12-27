use lsm6dsv_fsm::{
    fsm::{Fsm, FsmOutOfProgramMemoryError},
    fsm_resources::{Mask, NoShortTimersTwoLongTimers, OneMask, OneThresh},
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
    let mut fsm = Fsm::new(
        OneThresh(0.5),
        OneMask(Mask {
            neg_x: true,
            pos_v: true,
            ..Default::default()
        }),
        NoShortTimersTwoLongTimers(10, 10),
    );

    let _addr_set_thr = fsm.set_thresh_1(0.75)?;
    let x = fsm.conditions().long_timer1_done_or().all_greater_thresh1_or3();
    print!("{:?}", x);

    Ok(())
}
