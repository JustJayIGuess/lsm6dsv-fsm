# lsm6dsv-fsm
> A crate for generating code to write to LSM6DSV FSM.

See application note [AN5907](https://www.st.com/resource/en/application_note/an5907-lsm6dsv-finite-state-machine-stmicroelectronics.pdf) for info on the FSM.

Individual FSMs are constructed by creating a new `FsmProgrammer` with a given set of `resources`. The available resources are tracked as generics on the `FsmProgrammer` and determine which instructions are available. Instructions are successively called on the `FsmProgrammer` instance before it is added to a `Cluster`, which contains up to eight FSM programs and additionally stores global parameters and routing for the FSMs. A `Cluster` can then be exported to a `reg_config` json file similar to those produced by ST MEMS Studio.

```rust
// Create an FSM with one threshold, one mask and one short timer.
let mut fsm = FsmProgrammer::new(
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

// A simple FSM checking for free fall. This is taken from AN5907.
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

// Create the cluster of FSMs. Up to 8 FSMs can be added here.
let cluster = Cluster {
    data_rate: cluster::Odr::Hertz30,
    fsm_3: Some(FsmRoute::Int1(&fsm.compile())),
    ..Default::default()
};

// Write reg config to file. This can be read by
// [`st-mems-reg-config-conv`](https://crates.io/crates/st-mems-reg-config-conv).
std::fs::write(
    "free_fall_reg_config.json",
    cluster.export_to_json().unwrap(),
)
.unwrap();
```
