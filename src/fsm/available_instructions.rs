use crate::{
    conditions::Branch,
    fsm::{FsmOutOfProgramMemoryError, FsmProgrammer},
    instructions::{
        ComparisonMode, FsmAddress, FsmInstruction, FsmSource, InterruptMode, TamResetMode,
        Thresh1Or3ID, TimeCounterMode,
    },
    resources::{
        AnyAngleIntegration, AnyDecimation, AnyInputs, AnyMasks, AnyPreviousAxisSign, AnyThreshes,
        AnyTimers, HasAngleIntegration, HasOneMask, HasOneShortTimer, HasOneThresh,
        HasPreviousAxisSign, HasThreeMasks, HasThreeThreshes, HasTimer, HasTwoMasks,
        HasTwoShortTimers, HasTwoThreshes, Mask,
    },
};

use paste::paste;

type InstOut = Result<FsmAddress, FsmOutOfProgramMemoryError>;

macro_rules! instruction {
    (FsmInstruction::$inst:ident $(($($params:ident : $param_types:ty),+))? $({$($items:ident : $items_types:ty),+})?<
        THR: $thresh:ident,
        MSK: $mask:ident,
        TIM: $timer:ident,
        XIN: $input:ident,
        INT: $angle:ident,
        PAS: $pas:ident$(,)?
    >) => {
        impl<
            THR: $thresh,
            MSK: $mask,
            TIM: $timer,
            DEC: AnyDecimation,
            XIN: $input,
            INT: $angle,
            PAS: $pas,
        > FsmProgrammer<THR, MSK, TIM, DEC, XIN, INT, PAS>
        {
            paste! {
                #[doc = concat!(
                    "Add instruction [`",
                    stringify!($inst),
                    "`](crate::instructions::FsmInstruction::",
                    stringify!($inst),
                    ") to the FSM.\n",
                    "# Errors\n",
                    "Returns an [`FsmOutOfProgramMemoryError`] `Err` type if the FSM cannot fit the new instruction within",
                    "the maximum 256 bytes of program memory per FSM."
                )]
                pub fn [<$inst:snake>](&mut self, $($($params : $param_types),+)? $($($items : $items_types),+)?) -> InstOut {
                    self.push_instruction(FsmInstruction::$inst $(($($params),*))? $({$($items),*})?)
                }
            }
        }
    };
}

instruction!(
    FsmInstruction::StopAndSignal<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::Restart<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::RestartAndResetTam<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetResetPointerToNext<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::ClearResetPointer<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetParameter{ addr: FsmAddress, value: u8 }<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetRegisterValue{ addr: u8, value: u8 }<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SelectMaskA<
        THR: AnyThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SelectMaskB<
        THR: AnyThreshes,
        MSK: HasTwoMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SelectMaskC<
        THR: AnyThreshes,
        MSK: HasThreeMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::OutputAndSignal<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetThresh1(thresh: f32)<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetThresh2(thresh: f32)<
        THR: HasTwoThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SelectThresh1Or3(id: Thresh1Or3ID)<
        THR: HasThreeThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::ResetTam<
        THR: AnyThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetComparisonMode(mode: ComparisonMode)<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetTamResetMode(mode: TamResetMode)<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetFsmSource(source: FsmSource)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetTimer3(value: u8)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasOneShortTimer,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetTimer4(value: u8)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasTwoShortTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::IncrementLongCounter<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::DecrementLongCounter<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::ResetLongCounter<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::Jump{ condition: Branch, jump_addr_a: FsmAddress, jump_addr_b: FsmAddress }<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::ClearIntegratedGyroscope<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: HasAngleIntegration,
        PAS: HasPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetMaskA(mask: Mask)<
        THR: AnyThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetMaskB(mask: Mask)<
        THR: AnyThreshes,
        MSK: HasTwoMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetMaskC(mask: Mask)<
        THR: AnyThreshes,
        MSK: HasThreeMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetTimeCounterMode(mode: TimeCounterMode)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasTimer,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: HasPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::SetInterruptMode(mode: InterruptMode)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: HasPreviousAxisSign,
    >
);
instruction!(
    FsmInstruction::ResetOrNext(reset_or_next: Branch)<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        XIN: AnyInputs,
        INT: AnyAngleIntegration,
        PAS: AnyPreviousAxisSign,
    >
);
