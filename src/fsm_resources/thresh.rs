use half::f16;

use crate::fsm_resources::FsmResource;


pub trait NumThreshes: FsmResource {}
pub trait HasOneThresh: NumThreshes {}
pub trait HasTwoThreshes: HasOneThresh {}
pub trait HasThreeThreshes: HasTwoThreshes {}

pub struct NoThreshes;
impl FsmResource for NoThreshes {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl NumThreshes for NoThreshes {}

pub struct OneThresh(pub f16);
impl FsmResource for OneThresh {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl NumThreshes for OneThresh {}
impl HasOneThresh for OneThresh {}

pub struct TwoThreshes(pub f16, pub f16);
impl FsmResource for TwoThreshes {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl NumThreshes for TwoThreshes {}
impl HasOneThresh for TwoThreshes {}
impl HasTwoThreshes for TwoThreshes {}

pub struct ThreeThreshes(pub f16, pub f16, pub f16);
impl FsmResource for ThreeThreshes {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl NumThreshes for ThreeThreshes {}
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
