//! An example implementing the 'toggle' example given in AN5907 section 11.1.

use lsm6dsv_fsm::{
    cluster::{Cluster, FsmRoute, Odr},
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    resources::*,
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

    // Create the cluster of FSMs. Up to 8 FSMs can be added here.
    let cluster = Cluster {
        data_rate: Odr::Hertz30,
        fsm_1: Some(FsmRoute::Int2(&fsm.compile())),
        ..Default::default()
    };

    // Write reg config to file. This can be read by
    // [`st-mems-reg-config-conv`](https://crates.io/crates/st-mems-reg-config-conv).
    std::fs::write(
        "generated/toggle_reg_config.json",
        cluster.export_to_json().unwrap(),
    )
    .unwrap();

    cluster
        .export_to_rust("generated/toggle.rs", "TOGGLE")
        .unwrap();

    Ok(())
}
