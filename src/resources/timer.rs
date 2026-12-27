//! Timer resources.\
//! Note that the short and long timers are implemented together as the size of the variable
//! data section depends on both resources in a non-trivial way.

use crate::resources::FsmResource;

/// A trait implemented by types representing timer resources.
pub trait AnyTimers: FsmResource {}
/// A trait implemented by types representing timer resources where
/// there is at least one short timer value.
pub trait HasOneShortTimer: AnyTimers {}
/// A trait implemented by types representing timer resources where
/// there is at least two short timer values.
pub trait HasTwoShortTimers: HasOneShortTimer {}
/// A trait implemented by types representing timer resources where
/// there is at least one long timer value.
pub trait HasOneLongTimer: AnyTimers {}
/// A trait implemented by types representing timer resources where
/// there is at least two long timer values.
pub trait HasTwoLongTimers: HasOneLongTimer {}
/// A trait implemented by types representing timer resources where
/// there is at least one timer (short or long).
pub trait HasTimer: AnyTimers {}

/// A type representing FSMs without any timers.
pub struct NoTimers;
impl FsmResource for NoTimers {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl AnyTimers for NoTimers {}

/// A type representing FSMs with no short timers and one long timer.
pub struct NoShortTimersOneLongTimer(pub u16);
impl FsmResource for NoShortTimersOneLongTimer {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl AnyTimers for NoShortTimersOneLongTimer {}
impl HasOneLongTimer for NoShortTimersOneLongTimer {}
impl HasTimer for NoShortTimersOneLongTimer {}

/// A type representing FSMs with no short timers and two long timers.
pub struct NoShortTimersTwoLongTimers(pub u16, pub u16);
impl FsmResource for NoShortTimersTwoLongTimers {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl AnyTimers for NoShortTimersTwoLongTimers {}
impl HasOneLongTimer for NoShortTimersTwoLongTimers {}
impl HasTwoLongTimers for NoShortTimersTwoLongTimers {}
impl HasTimer for NoShortTimersTwoLongTimers {}

/// A type representing FSMs with one short timer and no long timers.
pub struct OneShortTimerNoLongTimer(pub u8);
impl FsmResource for OneShortTimerNoLongTimer {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl AnyTimers for OneShortTimerNoLongTimer {}
impl HasOneShortTimer for OneShortTimerNoLongTimer {}
impl HasTimer for OneShortTimerNoLongTimer {}

/// A type representing FSMs with one short timer and one long timer.
pub struct OneShortTimerOneLongTimer(pub u8, pub u16);
impl FsmResource for OneShortTimerOneLongTimer {
    const VARIABLE_DATA_SIZE: usize = 5;
}
impl AnyTimers for OneShortTimerOneLongTimer {}
impl HasOneShortTimer for OneShortTimerOneLongTimer {}
impl HasOneLongTimer for OneShortTimerOneLongTimer {}
impl HasTimer for OneShortTimerOneLongTimer {}

/// A type representing FSMs with one short timer and two long timers.
pub struct OneShortTimerTwoLongTimers(pub u8, pub u16, pub u16);
impl FsmResource for OneShortTimerTwoLongTimers {
    const VARIABLE_DATA_SIZE: usize = 7;
}
impl AnyTimers for OneShortTimerTwoLongTimers {}
impl HasOneShortTimer for OneShortTimerTwoLongTimers {}
impl HasOneLongTimer for OneShortTimerTwoLongTimers {}
impl HasTwoLongTimers for OneShortTimerTwoLongTimers {}
impl HasTimer for OneShortTimerTwoLongTimers {}

/// A type representing FSMs with two short timers and no long timers.
pub struct TwoShortTimersNoLongTimer(pub u8, pub u8);
impl FsmResource for TwoShortTimersNoLongTimer {
    const VARIABLE_DATA_SIZE: usize = 3;
}
impl AnyTimers for TwoShortTimersNoLongTimer {}
impl HasOneShortTimer for TwoShortTimersNoLongTimer {}
impl HasTwoShortTimers for TwoShortTimersNoLongTimer {}
impl HasTimer for TwoShortTimersNoLongTimer {}

/// A type representing FSMs with two short timers and one long timer.
pub struct TwoShortTimersOneLongTimer(pub u8, pub u8, pub u16);
impl FsmResource for TwoShortTimersOneLongTimer {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl AnyTimers for TwoShortTimersOneLongTimer {}
impl HasOneShortTimer for TwoShortTimersOneLongTimer {}
impl HasTwoShortTimers for TwoShortTimersOneLongTimer {}
impl HasOneLongTimer for TwoShortTimersOneLongTimer {}
impl HasTimer for TwoShortTimersOneLongTimer {}

/// A type representing FSMs with two short timers and two long timers.
pub struct TwoShortTimersTwoLongTimers(pub u8, pub u8, pub u16, pub u16);
impl FsmResource for TwoShortTimersTwoLongTimers {
    const VARIABLE_DATA_SIZE: usize = 8;
}
impl AnyTimers for TwoShortTimersTwoLongTimers {}
impl HasOneShortTimer for TwoShortTimersTwoLongTimers {}
impl HasTwoShortTimers for TwoShortTimersTwoLongTimers {}
impl HasOneLongTimer for TwoShortTimersTwoLongTimers {}
impl HasTwoLongTimers for TwoShortTimersTwoLongTimers {}
impl HasTimer for TwoShortTimersTwoLongTimers {}

// From 0|1
impl From<NoShortTimersOneLongTimer> for NoTimers {
    fn from(_value: NoShortTimersOneLongTimer) -> Self {
        Self
    } // to 0|0
}

// From 0|2
impl From<NoShortTimersTwoLongTimers> for NoTimers {
    fn from(_value: NoShortTimersTwoLongTimers) -> Self {
        Self
    } // to 0|0
}
impl From<NoShortTimersTwoLongTimers> for NoShortTimersOneLongTimer {
    fn from(value: NoShortTimersTwoLongTimers) -> Self {
        Self(value.0)
    } // to 0|1
}

// From 1|0
impl From<OneShortTimerNoLongTimer> for NoTimers {
    fn from(_value: OneShortTimerNoLongTimer) -> Self {
        Self
    } // to 0|0
}

// From 1|1
impl From<OneShortTimerOneLongTimer> for NoTimers {
    fn from(_value: OneShortTimerOneLongTimer) -> Self {
        Self
    } // to 0|0
}
impl From<OneShortTimerOneLongTimer> for NoShortTimersOneLongTimer {
    fn from(value: OneShortTimerOneLongTimer) -> Self {
        Self(value.1)
    } // to 0|1
}
impl From<OneShortTimerOneLongTimer> for OneShortTimerNoLongTimer {
    fn from(value: OneShortTimerOneLongTimer) -> Self {
        Self(value.0)
    } // to 1|0
}

// From 1|2
impl From<OneShortTimerTwoLongTimers> for NoTimers {
    fn from(_value: OneShortTimerTwoLongTimers) -> Self {
        Self
    }
} // to 0|0
impl From<OneShortTimerTwoLongTimers> for NoShortTimersOneLongTimer {
    fn from(value: OneShortTimerTwoLongTimers) -> Self {
        Self(value.1)
    }
} // to 0|1
impl From<OneShortTimerTwoLongTimers> for NoShortTimersTwoLongTimers {
    fn from(value: OneShortTimerTwoLongTimers) -> Self {
        Self(value.1, value.2)
    }
} // to 0|2
impl From<OneShortTimerTwoLongTimers> for OneShortTimerNoLongTimer {
    fn from(value: OneShortTimerTwoLongTimers) -> Self {
        Self(value.0)
    }
} // to 1|0
impl From<OneShortTimerTwoLongTimers> for OneShortTimerOneLongTimer {
    fn from(value: OneShortTimerTwoLongTimers) -> Self {
        Self(value.0, value.1)
    }
} // to 1|1

// From 2|0
impl From<TwoShortTimersNoLongTimer> for NoTimers {
    fn from(_value: TwoShortTimersNoLongTimer) -> Self {
        Self
    }
} // to 0|0
impl From<TwoShortTimersNoLongTimer> for OneShortTimerNoLongTimer {
    fn from(value: TwoShortTimersNoLongTimer) -> Self {
        Self(value.0)
    }
} // to 1|0

// From 2|1
impl From<TwoShortTimersOneLongTimer> for NoTimers {
    fn from(_value: TwoShortTimersOneLongTimer) -> Self {
        Self
    }
} // to 0|0
impl From<TwoShortTimersOneLongTimer> for NoShortTimersOneLongTimer {
    fn from(value: TwoShortTimersOneLongTimer) -> Self {
        Self(value.2)
    }
} // to 0|1
impl From<TwoShortTimersOneLongTimer> for OneShortTimerNoLongTimer {
    fn from(value: TwoShortTimersOneLongTimer) -> Self {
        Self(value.0)
    }
} // to 1|0
impl From<TwoShortTimersOneLongTimer> for OneShortTimerOneLongTimer {
    fn from(value: TwoShortTimersOneLongTimer) -> Self {
        Self(value.0, value.2)
    }
} // to 1|1
impl From<TwoShortTimersOneLongTimer> for TwoShortTimersNoLongTimer {
    fn from(value: TwoShortTimersOneLongTimer) -> Self {
        Self(value.0, value.1)
    }
} // to 2|0

// From 2|2
impl From<TwoShortTimersTwoLongTimers> for NoTimers {
    fn from(_value: TwoShortTimersTwoLongTimers) -> Self {
        Self
    }
} // to 0|0
impl From<TwoShortTimersTwoLongTimers> for NoShortTimersOneLongTimer {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.2)
    }
} // to 0|1
impl From<TwoShortTimersTwoLongTimers> for NoShortTimersTwoLongTimers {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.2, value.3)
    }
} // to 0|2
impl From<TwoShortTimersTwoLongTimers> for OneShortTimerNoLongTimer {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.0)
    }
} // to 1|0
impl From<TwoShortTimersTwoLongTimers> for OneShortTimerOneLongTimer {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.0, value.2)
    }
} // to 1|1
impl From<TwoShortTimersTwoLongTimers> for OneShortTimerTwoLongTimers {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.0, value.2, value.3)
    }
} // to 1|2
impl From<TwoShortTimersTwoLongTimers> for TwoShortTimersNoLongTimer {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.0, value.1)
    }
} // to 2|0
impl From<TwoShortTimersTwoLongTimers> for TwoShortTimersOneLongTimer {
    fn from(value: TwoShortTimersTwoLongTimers) -> Self {
        Self(value.0, value.1, value.2)
    }
} // to 2|1
