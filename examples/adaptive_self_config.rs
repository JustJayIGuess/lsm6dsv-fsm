//! An example implementing the 'adaptive self config' example given in AN5907 section 11.2.

use lsm6dsv_fsm::{
    cluster::{Cluster, FsmRoute, Odr},
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    instructions::InterruptMode,
    resources::*,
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

    // Create the cluster of FSMs. Up to 8 FSMs can be added here.
    let cluster = Cluster {
        data_rate: Odr::Hertz30,
        fsm_1: Some(FsmRoute::None(&fsm.compile())),
        ..Default::default()
    };

    // Write reg config to file. This can be read by
    // [`st-mems-reg-config-conv`](https://crates.io/crates/st-mems-reg-config-conv).
    std::fs::write(
        "adaptive_self_config_reg_config.json",
        cluster.export_to_json().unwrap(),
    )
    .unwrap();

    Ok(())
}
