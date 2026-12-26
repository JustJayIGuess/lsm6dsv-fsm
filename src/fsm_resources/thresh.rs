use crate::fsm_resources::FsmResource;

/// A trait implemented by types representing threshold resources.
pub trait ThreshResource: FsmResource {}
/// A trait implemented by types representing threshold resources where
/// there is at least one threshold value.
pub trait HasOneThresh: ThreshResource {}
/// A trait implemented by types representing threshold resources where
/// there is at least two threshold values.
pub trait HasTwoThreshes: HasOneThresh {}
/// A trait implemented by types representing threshold resources where
/// there are three threshold values.
pub trait HasThreeThreshes: HasTwoThreshes {}

/// A type representing FSMs without any thresholds.
pub struct NoThreshes;
impl FsmResource for NoThreshes {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl ThreshResource for NoThreshes {}

/// A type representing FSMs with one threshold.
/// Note that the f32 will be internally converted to an f16.
pub struct OneThresh(pub f32);
impl FsmResource for OneThresh {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl ThreshResource for OneThresh {}
impl HasOneThresh for OneThresh {}

/// A type representing FSMs with two thresholds.
/// Note that the f32s will be internally converted to f16s.
pub struct TwoThreshes(pub f32, pub f32);
impl FsmResource for TwoThreshes {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl ThreshResource for TwoThreshes {}
impl HasOneThresh for TwoThreshes {}
impl HasTwoThreshes for TwoThreshes {}

/// A type representing FSMs with three thresholds.
/// Note that the f32s will be internally converted to f16s.
pub struct ThreeThreshes(pub f32, pub f32, pub f32);
impl FsmResource for ThreeThreshes {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl ThreshResource for ThreeThreshes {}
impl HasOneThresh for ThreeThreshes {}
impl HasTwoThreshes for ThreeThreshes {}
impl HasThreeThreshes for ThreeThreshes {}

impl From<ThreeThreshes> for TwoThreshes {
    fn from(value: ThreeThreshes) -> Self {
        Self(value.0, value.1)
    }
}

impl From<ThreeThreshes> for OneThresh {
    fn from(value: ThreeThreshes) -> Self {
        Self(value.0)
    }
}

impl From<ThreeThreshes> for NoThreshes {
    fn from(_value: ThreeThreshes) -> Self {
        Self
    }
}

impl From<TwoThreshes> for OneThresh {
    fn from(value: TwoThreshes) -> Self {
        Self(value.0)
    }
}

impl From<TwoThreshes> for NoThreshes {
    fn from(_value: TwoThreshes) -> Self {
        Self
    }
}

impl From<OneThresh> for NoThreshes {
    fn from(_value: OneThresh) -> Self {
        Self
    }
}
