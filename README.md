# lsm6dsv-fsm
> A crate for generating code to write to LSM6DSV FSM.

See application note [AN5907](https://www.st.com/resource/en/application_note/an5907-lsm6dsv-finite-state-machine-stmicroelectronics.pdf) for info on the FSM.

Individual FSMs are constructed by creating a new `FsmProgrammer` with a given set of `resources`. The available resources are tracked as generics on the `FsmProgrammer` and determine which instructions are available. Instructions are successively called on the `FsmProgrammer` instance before it is added to a `Cluster`, which contains up to eight FSM programs and additionally stores global parameters and routing for the FSMs. A `Cluster` can then be exported to a `reg_config` json file similar to those produced by ST MEMS Studio.

```rust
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

    // Thanks to checks on resources, .short_timer4_done() or .long_timer[x]_done() will give a compiler error
    // and not appear in autocomplete suggestions :). This is done on all conditions and instructions.
    fsm.reset_or_next(fsm.conditions().never_or().short_timer3_done())?;
    fsm.restart_and_reset_tam()?;

    // Create the cluster of FSMs. Up to 8 FSMs can be added here.
    let cluster = Cluster {
        data_rate: Odr::Hertz30,
        fsm_1: Some(FsmRoute::Int2(&fsm.compile())),
        ..Default::default()
    };

    // Export to a const array of addresses and values that can be written by a crate such as `lsm6dsv`
    // (lsm6dsv::asynch::Lsm6dsv::write_configuration).
    cluster
        .export_to_rust("generated/toggle.rs", "TOGGLE")
        .unwrap();

    Ok(())
}
```
