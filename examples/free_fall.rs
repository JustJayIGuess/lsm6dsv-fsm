use lsm6dsv_fsm::{
    cluster::{self, Cluster, FsmRoute},
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    instructions::ComparisonMode,
    resources::{
        Mask, NoAngleIntegration, NoDecimation, NoPreviousAxisSign, NormalInputs, OneMask,
        OneShortTimerNoLongTimer, OneThresh,
    },
};

fn main() -> Result<(), FsmOutOfProgramMemoryError> {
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

    let cluster = Cluster {
        data_rate: cluster::Odr::Hertz30,
        fsm_3: Some(FsmRoute::Int1(&fsm.compile())),
        ..Default::default()
    };

    std::fs::write(
        "free_fall_reg_config.json",
        cluster.export_to_json().unwrap(),
    )
    .unwrap();

    let fsm_bytes = fsm.compile().bytes;

    for byte in &fsm_bytes[..6] {
        println!("{byte:08b}");
    }
    println!("--------");
    for byte in &fsm_bytes[6..] {
        print!("{byte:02x} ");
    }
    println!();

    Ok(())
}
