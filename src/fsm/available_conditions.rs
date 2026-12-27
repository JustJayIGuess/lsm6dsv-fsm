use core::marker::PhantomData;

use paste::paste;

use crate::{
    conditions::{Branch, Condition},
    resources::{
        AnyMasks, AnyPreviousAxisSign, AnyThreshes, AnyTimers, HasOneLongTimer, HasOneMask,
        HasOneShortTimer, HasOneThresh, HasPreviousAxisSign, HasTwoLongTimers, HasTwoShortTimers,
        HasTwoThreshes,
    },
};

pub trait FirstCondition {}

/// Use this to get conditions that are available to this FSM.\
/// Note that some conditions described in AN5907 will not be available as they
/// require resources not present in this FSM.
pub struct FsmConditions<THR: AnyThreshes, MSK: AnyMasks, TIM: AnyTimers, PAS: AnyPreviousAxisSign>
{
    _threshes: PhantomData<THR>,
    _masks: PhantomData<MSK>,
    _timers: PhantomData<TIM>,
    _previous_axis_sign: PhantomData<PAS>,
}

impl<THR: AnyThreshes, MSK: AnyMasks, TIM: AnyTimers, PAS: AnyPreviousAxisSign>
    FsmConditions<THR, MSK, TIM, PAS>
{
    pub fn new() -> Self {
        Self {
            _threshes: PhantomData,
            _masks: PhantomData,
            _timers: PhantomData,
            _previous_axis_sign: PhantomData,
        }
    }
}

pub struct OneFsmCondition<
    FIRST: FirstCondition,
    THR: AnyThreshes,
    MSK: AnyMasks,
    TIM: AnyTimers,
    PAS: AnyPreviousAxisSign,
> {
    _first: PhantomData<FIRST>,
    _threshes: PhantomData<THR>,
    _masks: PhantomData<MSK>,
    _timers: PhantomData<TIM>,
    _previous_axis_sign: PhantomData<PAS>,
    first_condition: Condition,
}

macro_rules! condition_and_compatibilities {
    (Condition::$condition:ident<
        THR: $thresh:ident,
        MSK: $mask:ident,
        TIM: $timer:ident,
        PAS: $pas:ident
    > {
        $(Condition::$compats:ident),* $(,)?
    }) => {
        paste! {
            pub struct [<First $condition>];
            impl FirstCondition for [<First $condition>] {}
            impl<
                THR: $thresh,
                MSK: $mask,
                TIM: $timer,
                PAS: $pas
            > OneFsmCondition<[<First $condition>], THR, MSK, TIM, PAS>
            {
                pub(crate) fn new() -> Self {
                    Self {
                        _first: PhantomData,
                        _threshes: PhantomData,
                        _masks: PhantomData,
                        _timers: PhantomData,
                        _previous_axis_sign: PhantomData,
                        first_condition: Condition::$condition,
                    }
                }
            }
            impl<
                THR: $thresh,
                MSK: $mask,
                TIM: $timer,
                PAS: $pas
            > FsmConditions<THR, MSK, TIM, PAS> {
                #[doc = concat!("Make the first condition [`", stringify!($condition), "`](`crate::conditions::Condition::", stringify!($condition), "`).")]
                pub fn [<$condition:snake _or>](self) -> OneFsmCondition<[<First $condition>], THR, MSK, TIM, PAS> {
                    OneFsmCondition::<[<First $condition>], _, _, _, _>::new()
                }
            }

            $(
                impl<
                    THR: $thresh,
                    MSK: $mask,
                    TIM: $timer,
                    PAS: $pas
                > OneFsmCondition<[<First $compats>], THR, MSK, TIM, PAS> {
                    #[doc = concat!("Make the second condition [`", stringify!($condition), "`](`crate::conditions::Condition::", stringify!($condition), "`).")]
                    pub fn [<$condition:snake>](self) -> Branch {
                        Branch {
                            condition_a: self.first_condition,
                            condition_b: Condition::$condition,
                        }
                    }
                }
            )*
        }
    };
}

condition_and_compatibilities!(
    Condition::Never<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::LongTimer1Done<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasOneLongTimer,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        // Condition::LongTimer2Done,
        // Condition::ShortTimer3Done,
        // Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::LongTimer2Done<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasTwoLongTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        // Condition::LongTimer1Done,
        // Condition::ShortTimer3Done,
        // Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::ShortTimer3Done<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasOneShortTimer,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        // Condition::LongTimer1Done,
        // Condition::LongTimer2Done,
        // Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::ShortTimer4Done<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: HasTwoShortTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        // Condition::LongTimer1Done,
        // Condition::LongTimer2Done,
        // Condition::ShortTimer3Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyGreaterThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        // Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyGreaterThresh2<
        THR: HasTwoThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyLessThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        // Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyLessThresh2<
        THR: HasTwoThreshes,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AllGreaterThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AllLessThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyGreaterNegThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        // Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::AnyLessNegThresh1Or3<
        THR: HasOneThresh,
        MSK: HasOneMask,
        TIM: AnyTimers,
        PAS: AnyPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        // Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::PositiveZeroCrossing,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::PositiveZeroCrossing<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        PAS: HasPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::NegativeZeroCrossing,
    }
);
condition_and_compatibilities!(
    Condition::NegativeZeroCrossing<
        THR: AnyThreshes,
        MSK: AnyMasks,
        TIM: AnyTimers,
        PAS: HasPreviousAxisSign
    > {
        Condition::Never,
        Condition::LongTimer1Done,
        Condition::LongTimer2Done,
        Condition::ShortTimer3Done,
        Condition::ShortTimer4Done,
        Condition::AnyGreaterThresh1Or3,
        Condition::AnyGreaterThresh2,
        Condition::AnyLessThresh1Or3,
        Condition::AnyLessThresh2,
        Condition::AllGreaterThresh1Or3,
        Condition::AllLessThresh1Or3,
        Condition::AnyGreaterNegThresh1Or3,
        Condition::AnyLessNegThresh1Or3,
        Condition::PositiveZeroCrossing,
    }
);
