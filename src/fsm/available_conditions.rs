use core::marker::PhantomData;

use paste::paste;

use crate::{
    conditions::{Branch, Condition},
    fsm_resources::{
        HasOneLongTimer, HasOneMask, HasOneShortTimer, HasOneThresh, HasTwoLongTimers,
        HasTwoShortTimers, HasTwoThreshes, MaskResource, ThreshResource, TimerResource,
    },
};

pub trait FirstCondition {}

/// Use this to get conditions that are available to this FSM.\
/// Note that some conditions described in AN5907 will not be available as they
/// require resources not present in this FSM.
pub struct FsmConditions<TH: ThreshResource, MA: MaskResource, TI: TimerResource> {
    _threshes: PhantomData<TH>,
    _masks: PhantomData<MA>,
    _timers: PhantomData<TI>,
}

impl<TH: ThreshResource, MA: MaskResource, TI: TimerResource> FsmConditions<TH, MA, TI> {
    pub fn new() -> Self {
        Self {
            _threshes: PhantomData,
            _masks: PhantomData,
            _timers: PhantomData,
        }
    }
}

pub struct OneFsmCondition<
    FIRST: FirstCondition,
    TH: ThreshResource,
    MA: MaskResource,
    TI: TimerResource,
> {
    _threshes: PhantomData<TH>,
    _masks: PhantomData<MA>,
    _timers: PhantomData<TI>,
    _first: PhantomData<FIRST>,
    first_condition: Condition,
}

macro_rules! condition_and_compatibilities {
    (Condition::$condition:ident<TH: $thresh:ident, MA: $mask:ident, TI: $timer:ident> {
        $(Condition::$compats:ident),* $(,)?
    }) => {
        paste! {
            pub struct [<First $condition>];
            impl FirstCondition for [<First $condition>] {}
            impl<TH: $thresh, MA: $mask, TI: $timer>
                OneFsmCondition<[<First $condition>], TH, MA, TI>
            {
                pub(crate) fn new() -> Self {
                    Self {
                        _threshes: PhantomData,
                        _masks: PhantomData,
                        _timers: PhantomData,
                        _first: PhantomData,
                        first_condition: Condition::$condition,
                    }
                }
            }
            impl<TH: $thresh, MA: $mask, TI: $timer> FsmConditions<TH, MA, TI> {
                #[doc = concat!("Make the first condition [`", stringify!($condition), "`](`crate::conditions::Condition::", stringify!($condition), "`).")]
                pub fn [<$condition:snake _or>](self) -> OneFsmCondition<[<First $condition>], TH, MA, TI> {
                    OneFsmCondition::<[<First $condition>], _, _, _>::new()
                }
            }

            $(
                impl<TH: $thresh, MA: $mask, TI: $timer> OneFsmCondition<[<First $compats>], TH, MA, TI> {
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
    Condition::Never<TH: ThreshResource, MA: MaskResource, TI: TimerResource> {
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
    Condition::LongTimer1Done<TH: ThreshResource, MA: MaskResource, TI: HasOneLongTimer> {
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
    Condition::LongTimer2Done<TH: ThreshResource, MA: MaskResource, TI: HasTwoLongTimers> {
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
    Condition::ShortTimer3Done<TH: ThreshResource, MA: MaskResource, TI: HasOneShortTimer> {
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
    Condition::ShortTimer4Done<TH: ThreshResource, MA: MaskResource, TI: HasTwoShortTimers> {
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
    Condition::AnyGreaterThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AnyGreaterThresh2<TH: HasTwoThreshes, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AnyLessThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AnyLessThresh2<TH: HasTwoThreshes, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AllGreaterThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AllLessThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AnyGreaterNegThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::AnyLessNegThresh1Or3<TH: HasOneThresh, MA: HasOneMask, TI: TimerResource> {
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
    Condition::PositiveZeroCrossing<TH: ThreshResource, MA: MaskResource, TI: TimerResource> {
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
    Condition::NegativeZeroCrossing<TH: ThreshResource, MA: MaskResource, TI: TimerResource> {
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
